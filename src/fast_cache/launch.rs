use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use crate::config::Config;
use crate::fast_cache::baker::{AssetBaker, BakeReport, LayerKind};
use crate::fast_cache::watcher;
use crate::fast_cache::{appcds, hash, paths as cache_paths};
use crate::instance::Instance;

pub type Log = Arc<dyn Fn(String) + Send + Sync>;

#[derive(Clone, Debug)]
pub struct FastCacheLaunch {
    pub base: PathBuf,
    pub mods: PathBuf,
    pub jsa: Option<PathBuf>,
    pub lazy_data_fixer: bool,
}

impl FastCacheLaunch {
    /// JVM flags.  The client reads the paths from system properties; the
    /// `--fastCache*` game arguments below are also passed for compatibility
    /// with a custom client argument parser (Minecraft's own parser calls
    /// `allowsUnrecognizedOptions()`, so they are harmless on vanilla).
    pub fn jvm_args(&self) -> Vec<String> {
        let mut args = vec![
            "-Dfastcache.enabled=true".to_string(),
            format!("-Dfastcache.base={}", self.base.display()),
            format!("-Dfastcache.mods={}", self.mods.display()),
        ];
        if self.lazy_data_fixer {
            args.push("-Dfastcache.lazyDataFixer=true".to_string());
        }
        if let Some(jsa) = self.jsa.as_ref() {
            args.extend(appcds::static_args(jsa));
        }
        args
    }

    pub fn game_args(&self) -> Vec<String> {
        vec![
            "--fastCacheBase".to_string(),
            self.base.to_string_lossy().into_owned(),
            "--fastCacheMods".to_string(),
            self.mods.to_string_lossy().into_owned(),
        ]
    }
}

/// Called from `launch_inner` right before the Java command is built.
///
/// * If both layers exist and their cheap stamps match, the paths are returned
///   immediately and the JVM starts with the fast path enabled.
/// * Otherwise a baking thread is started and `None` is returned: the user is
///   never blocked, Minecraft starts in standard mode and the next click is fast.
pub fn prepare_launch(
    instance: &Instance,
    client_jar: &Path,
    asset_index_id: &str,
    assets_dir: &Path,
    config: &Config,
    log: &Log,
) -> Option<FastCacheLaunch> {
    if !config.fast_launch || !crate::fast_cache::supports(&instance.mc_version) {
        return None;
    }
    let version = instance.mc_version.as_str();
    let base = cache_paths::base_path(version);
    let mods = cache_paths::mods_path(instance);
    let base_sources = base_sources(client_jar, asset_index_id, assets_dir);
    let mod_sources = watcher::mod_files(&instance.mods_dir());

    let base_ready = cache_ready(&base, &base_sources);
    let mods_ready = cache_ready(&mods, &mod_sources);

    start_mods_watcher(instance, version, log.clone());

    if !base_ready {
        let output = base.clone();
        let sources = base_sources.clone();
        let client_jar = client_jar.to_path_buf();
        let index = asset_index_path(assets_dir, asset_index_id);
        let objects = assets_dir.join("objects");
        let job_log = log.clone();
        let done_log = log.clone();
        spawn_bake(
            "base_client.bin",
            output.clone(),
            move || {
                bake_base(
                    &client_jar,
                    index.as_deref(),
                    &objects,
                    &output,
                    &sources,
                    &job_log,
                )
            },
            done_log,
        );
    }
    if !mods_ready {
        let output = mods.clone();
        let sources = mod_sources.clone();
        let job_log = log.clone();
        let done_log = log.clone();
        spawn_bake(
            "mods_patch.bin",
            output.clone(),
            move || bake_mods(&output, &sources, &job_log),
            done_log,
        );
    }

    if base_ready && mods_ready {
        // Pass the archive path even when it does not exist yet: the JDK's
        // AutoCreateSharedArchive writes it on the first clean exit and maps
        // it on every later run.
        let jsa = Some(appcds::jsa_path(instance));
        log(format!(
            "Fast Launch: layered cache ready (base + {} mod jars)",
            mod_sources.len()
        ));
        Some(FastCacheLaunch {
            base,
            mods,
            jsa,
            lazy_data_fixer: true,
        })
    } else {
        log(
            "Fast Launch: cache is being prepared in the background; starting in standard mode"
                .into(),
        );
        None
    }
}

/// Start the watcher once per instance.  It regenerates only `mods_patch.bin`.
pub fn start_mods_watcher(instance: &Instance, version: &str, log: Log) {
    static WATCHED: OnceLock<Mutex<HashSet<PathBuf>>> = OnceLock::new();
    let watched = WATCHED.get_or_init(|| Mutex::new(HashSet::new()));
    let mods_dir = instance.mods_dir();
    let key = mods_dir.clone();
    let should_start = watched
        .lock()
        .map(|mut set| set.insert(key))
        .unwrap_or(false);
    if !should_start {
        return;
    }

    let output = cache_paths::mods_path(instance);
    let version = version.to_string();
    let mods_dir_clone = mods_dir.clone();
    let log_for_change = log.clone();
    let callback = move || {
        let sources = watcher::mod_files(&mods_dir_clone);
        let log = log_for_change.clone();
        if let Err(error) = bake_mods(&output, &sources, &log) {
            log(format!("Fast Launch: mod patch rebuild failed: {}", error));
        } else {
            log(format!(
                "Fast Launch: mod patch rebuilt for {} ({} jars)",
                version,
                sources.len()
            ));
        }
    };
    if let Err(error) = watcher::watch_mods(&mods_dir, callback) {
        log(format!("Fast Launch: mod watcher unavailable: {}", error));
    } else {
        log("Fast Launch: watching /mods for changes".into());
    }
}

/// Public entry point for the UI ("Rebuild now" button) and for a startup
/// prewarm call.  It runs synchronously; callers that do not want to block
/// should use `prewarm_async`.
pub fn bake_all(
    instance: &Instance,
    client_jar: &Path,
    asset_index_id: &str,
    assets_dir: &Path,
    log: &Log,
) -> Result<(BakeReport, BakeReport), String> {
    let base = cache_paths::base_path(&instance.mc_version);
    let mods = cache_paths::mods_path(instance);
    let base_sources = base_sources(client_jar, asset_index_id, assets_dir);
    let mod_sources = watcher::mod_files(&instance.mods_dir());
    let index = asset_index_path(assets_dir, asset_index_id);
    let objects = assets_dir.join("objects");
    let base_report = bake_base(
        client_jar,
        index.as_deref(),
        &objects,
        &base,
        &base_sources,
        log,
    )?;
    let mods_report = bake_mods(&mods, &mod_sources, log)?;
    Ok((base_report, mods_report))
}

pub fn prewarm_async(
    instance: &Instance,
    client_jar: PathBuf,
    asset_index_id: String,
    assets_dir: PathBuf,
    log: Log,
) {
    let base = cache_paths::base_path(&instance.mc_version);
    let mods = cache_paths::mods_path(instance);
    let base_sources = base_sources(&client_jar, &asset_index_id, &assets_dir);
    let mod_sources = watcher::mod_files(&instance.mods_dir());
    let index = asset_index_path(&assets_dir, &asset_index_id);
    let objects = assets_dir.join("objects");

    {
        let output = base.clone();
        let sources = base_sources;
        let job_log = log.clone();
        let done_log = log.clone();
        spawn_bake(
            "base_client.bin",
            output.clone(),
            move || {
                bake_base(
                    &client_jar,
                    index.as_deref(),
                    &objects,
                    &output,
                    &sources,
                    &job_log,
                )
            },
            done_log,
        );
    }
    {
        let output = mods.clone();
        let sources = mod_sources;
        let job_log = log.clone();
        spawn_bake(
            "mods_patch.bin",
            output.clone(),
            move || bake_mods(&output, &sources, &job_log),
            log,
        );
    }
}

fn bake_base(
    client_jar: &Path,
    asset_index: Option<&Path>,
    objects_dir: &Path,
    output: &Path,
    sources: &[PathBuf],
    log: &Log,
) -> Result<BakeReport, String> {
    log(format!(
        "Fast Launch: baking base client from {}",
        client_jar.display()
    ));
    let mut baker = AssetBaker::new(LayerKind::Base, output);
    baker.ingest_jar(client_jar)?;
    if let Some(index) = asset_index {
        match baker.ingest_asset_index(index, objects_dir) {
            Ok(count) => log(format!(
                "Fast Launch: {} sound/JSON assets from the asset index",
                count
            )),
            Err(error) => log(format!("Fast Launch: asset index skipped: {}", error)),
        }
    }
    let report = baker.finish(sources)?;
    log(format!(
        "Fast Launch: base_client.bin ready ({} entries, {} pages, {:.1} MiB)",
        report.entries,
        report.pages,
        report.bytes as f64 / (1024.0 * 1024.0)
    ));
    if !report.skipped.is_empty() {
        log(format!(
            "Fast Launch: {} textures skipped (too large or undecodable)",
            report.skipped.len()
        ));
    }
    Ok(report)
}

fn bake_mods(output: &Path, sources: &[PathBuf], log: &Log) -> Result<BakeReport, String> {
    let mut baker = AssetBaker::new(LayerKind::Mods, output);
    for jar in sources {
        if let Err(error) = baker.ingest_jar(jar) {
            log(format!("Fast Launch: {} skipped: {}", jar.display(), error));
        }
    }
    let report = baker.finish(sources)?;
    log(format!(
        "Fast Launch: mods_patch.bin ready ({} entries, {} pages, {:.1} MiB)",
        report.entries,
        report.pages,
        report.bytes as f64 / (1024.0 * 1024.0)
    ));
    Ok(report)
}

fn spawn_bake<F>(label: &'static str, output: PathBuf, job: F, log: Log)
where
    F: FnOnce() -> Result<BakeReport, String> + Send + 'static,
{
    if !claim(&output) {
        return;
    }
    std::thread::Builder::new()
        .name(format!("fastcache-{}", label))
        .spawn(move || {
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(job));
            release(&output);
            match result {
                Ok(Ok(_)) => {}
                Ok(Err(error)) => log(format!("Fast Launch: {} failed: {}", label, error)),
                Err(_) => log(format!("Fast Launch: {} panicked", label)),
            }
        })
        .ok();
}

fn claim(path: &Path) -> bool {
    static BAKING: OnceLock<Mutex<HashSet<PathBuf>>> = OnceLock::new();
    BAKING
        .get_or_init(|| Mutex::new(HashSet::new()))
        .lock()
        .map(|mut set| set.insert(path.to_path_buf()))
        .unwrap_or(false)
}

fn release(path: &Path) {
    static BAKING: OnceLock<Mutex<HashSet<PathBuf>>> = OnceLock::new();
    if let Some(set) = BAKING.get() {
        if let Ok(mut set) = set.lock() {
            set.remove(path);
        }
    }
}

fn cache_ready(path: &Path, sources: &[PathBuf]) -> bool {
    if !path.is_file() {
        return false;
    }
    let stamp = path.with_extension("stamp");
    if !hash::stamp_valid(sources, &stamp) {
        return false;
    }
    // Cheap structural check before telling Java to map the file.
    std::fs::metadata(path)
        .map(|meta| meta.len() >= 64)
        .unwrap_or(false)
}

fn base_sources(client_jar: &Path, asset_index_id: &str, assets_dir: &Path) -> Vec<PathBuf> {
    let mut sources = vec![client_jar.to_path_buf()];
    if let Some(index) = asset_index_path(assets_dir, asset_index_id) {
        sources.push(index);
    }
    sources
}

fn asset_index_path(assets_dir: &Path, asset_index_id: &str) -> Option<PathBuf> {
    let path = assets_dir
        .join("indexes")
        .join(format!("{}.json", asset_index_id));
    path.is_file().then_some(path)
}

/// A deep validation for a background maintenance task.  It hashes the source
/// jars and compares them with the header; the Play path intentionally only
/// uses the cheap stamp.
pub fn deep_validate(path: &Path, sources: &[PathBuf]) -> bool {
    let Some(header_hash) = hash::header_hash(path) else {
        return false;
    };
    let Ok(computed) = hash::combine_sources(sources) else {
        return false;
    };
    header_hash == computed
}

/// Stops the optional background worker in tests/tools.  The launcher keeps it
/// running for the process lifetime.
pub static STOP: AtomicBool = AtomicBool::new(false);

pub fn stop_requested() -> bool {
    STOP.load(Ordering::Relaxed)
}
