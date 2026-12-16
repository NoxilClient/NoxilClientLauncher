use crate::config::Config;
use crate::http;
use crate::instance::Instance;
use crate::md5;
use crate::paths;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashSet;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const MANIFEST_URL: &str = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";
const FABRIC_META: &str = "https://meta.fabricmc.net";
const ORNITHE_META: &str = "https://meta.ornithemc.net";
const FABRIC_MAVEN: &str = "https://maven.fabricmc.net/";

#[derive(Clone, Debug)]
pub struct LaunchResult {
    pub ok: bool,
    pub error: String,
    pub pid: Option<u32>,
    /// True when the game was launched through the warm-standby bridge.
    pub warm: bool,
}

impl LaunchResult {
    fn ok(pid: Option<u32>) -> Self {
        Self {
            ok: true,
            error: String::new(),
            pid,
            warm: false,
        }
    }
    fn warm_ok(pid: Option<u32>) -> Self {
        Self {
            ok: true,
            error: String::new(),
            pid,
            warm: true,
        }
    }
    fn fail(error: impl Into<String>) -> Self {
        Self {
            ok: false,
            error: error.into(),
            pid: None,
            warm: false,
        }
    }
}

/// Loopback coordinates passed to the Java standby bridge.
#[derive(Clone, Debug)]
pub struct Bridge {
    pub port: u16,
    pub token: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct LaunchPlan {
    format: String,
    instance: String,
    version: String,
    loader: String,
    java: String,
    id: String,
    main_class: String,
    asset_index_id: String,
    client_jar: String,
    natives_dir: String,
    classpath: String,
    extra_args: Vec<String>,
    jvm_args: Vec<String>,
    library_count: usize,
    has_natives: bool,
}

fn string(value: &Value, key: &str) -> String {
    value
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string()
}

fn array<'a>(value: &'a Value, key: &str) -> &'a [Value] {
    value
        .get(key)
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[])
}

fn boolean(value: &Value, key: &str, default: bool) -> bool {
    value.get(key).and_then(Value::as_bool).unwrap_or(default)
}

fn download_agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(180))
        .user_agent("GlacierClient/1.0 (NOXIL CLIENT)")
        .build()
}

fn ensure_file(url: &str, destination: &Path) -> Result<(), String> {
    if destination.exists()
        && fs::metadata(destination)
            .map(|m| m.len() > 0)
            .unwrap_or(false)
    {
        return Ok(());
    }
    paths::ensure_parent(destination);
    let response = download_agent()
        .get(url)
        .call()
        .map_err(|e| format!("{}", e))?;
    let expected = response
        .header("Content-Length")
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(0);
    let mut reader = response.into_reader();
    let mut buffer = Vec::with_capacity(expected.min(8 * 1024 * 1024));
    reader
        .read_to_end(&mut buffer)
        .map_err(|e| format!("read: {}", e))?;
    if expected > 0 && buffer.len() != expected {
        return Err(format!(
            "incomplete download ({} of {})",
            buffer.len(),
            expected
        ));
    }
    fs::write(destination, &buffer).map_err(|e| format!("write: {}", e))
}

fn download_many(
    jobs: &[(String, PathBuf)],
    log: &(impl Fn(String) + Sync),
    label: &str,
    threads: usize,
) -> Result<(), String> {
    if jobs.is_empty() {
        return Ok(());
    }
    let index = Arc::new(AtomicUsize::new(0));
    let failures = Arc::new(Mutex::new(0usize));
    let done = Arc::new(AtomicUsize::new(0usize));
    let total = jobs.len();
    let workers = threads.max(1).min(total);
    std::thread::scope(|scope| {
        for _ in 0..workers {
            let failures = Arc::clone(&failures);
            let done = Arc::clone(&done);
            let index = Arc::clone(&index);
            scope.spawn(move || loop {
                let i = index.fetch_add(1, Ordering::Relaxed);
                if i >= total {
                    break;
                }
                let (url, path) = &jobs[i];
                if let Err(error) = ensure_file(url, path) {
                    *failures.lock().unwrap() += 1;
                    log(format!("{} failed: {} ({})", label, path.display(), error));
                }
                let count = done.fetch_add(1, Ordering::Relaxed) + 1;
                if count % 200 == 0 || count == total {
                    log(format!("{}: {}/{}", label, count, total));
                }
            });
        }
    });
    let count = *failures.lock().unwrap();
    if count == 0 {
        Ok(())
    } else {
        Err(format!(
            "Some {} were not downloaded ({})",
            label.to_lowercase(),
            count
        ))
    }
}

fn ensure_vanilla(version: &str, log: &(impl Fn(String) + Sync)) -> Result<Value, String> {
    let path = paths::versions_dir()
        .join(version)
        .join(format!("{}.json", version));
    if path.exists() {
        return serde_json::from_str(&fs::read_to_string(path).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string());
    }
    log("Downloading the Mojang version manifest".into());
    let manifest: Value = serde_json::from_str(&http::get_text(MANIFEST_URL)?)
        .map_err(|e| format!("manifest JSON: {}", e))?;
    let entry = array(&manifest, "versions")
        .iter()
        .find(|v| string(v, "id") == version)
        .ok_or_else(|| format!("Unknown Minecraft version: {}", version))?;
    log(format!("Downloading Minecraft {}", version));
    let document: Value = serde_json::from_str(&http::get_text(&string(entry, "url"))?)
        .map_err(|e| format!("version JSON: {}", e))?;
    paths::write(&path, document.to_string().as_bytes()).map_err(|e| e.to_string())?;
    Ok(document)
}

fn ornithe_libraries() -> Vec<(String, String)> {
    vec![
        (
            "it.unimi.dsi:fastutil:8.5.19".into(),
            "https://repo1.maven.org/maven2/".into(),
        ),
        (
            "org.apache.logging.log4j:log4j-api:2.24.3".into(),
            "https://repo1.maven.org/maven2/".into(),
        ),
        (
            "org.apache.logging.log4j:log4j-core:2.24.3".into(),
            "https://repo1.maven.org/maven2/".into(),
        ),
        (
            "com.mojang:brigadier:1.0.18".into(),
            "https://libraries.minecraft.net/".into(),
        ),
        (
            "org.slf4j:slf4j-api:2.0.17".into(),
            "https://repo1.maven.org/maven2/".into(),
        ),
    ]
}

fn ensure_loader_profile(
    loader: &str,
    mc_version: &str,
    log: &(impl Fn(String) + Sync),
) -> Result<(Value, String, String), String> {
    let ornithe_backend = loader == "ornithe" || mc_version == "1.12.2";
    let legacy_fabric = loader == "fabric" && mc_version == "1.12.2";
    let base = if ornithe_backend {
        ORNITHE_META
    } else {
        FABRIC_META
    };
    let label = if legacy_fabric {
        "Fabric"
    } else if ornithe_backend {
        "Ornithe"
    } else {
        "Fabric"
    };

    log(format!("Looking up {} Loader", label));
    let list_url = if ornithe_backend {
        format!("{}/v3/versions/fabric-loader", base)
    } else {
        format!(
            "{}/v2/versions/loader/{}",
            base,
            urlencoding::encode(mc_version)
        )
    };
    let list: Value = serde_json::from_str(&http::get_text(&list_url)?)
        .map_err(|e| format!("loader list JSON: {}", e))?;
    let entries: &[Value] = match list.as_array() {
        Some(values) => values.as_slice(),
        None => &[],
    };
    let mut loader_version = String::new();
    for entry in entries {
        let candidate = if ornithe_backend {
            string(entry, "version")
        } else {
            entry
                .get("loader")
                .map(|v| string(v, "version"))
                .unwrap_or_default()
        };
        let stable = if ornithe_backend {
            boolean(entry, "stable", false)
        } else {
            entry
                .get("loader")
                .map(|v| boolean(v, "stable", false))
                .unwrap_or(false)
        };
        if candidate.is_empty() {
            continue;
        }
        if loader_version.is_empty() || stable {
            loader_version = candidate.clone();
        }
        if stable {
            break;
        }
    }
    if loader_version.is_empty() {
        return Err(format!("No {} Loader available for {}", label, mc_version));
    }

    let profile_url = if ornithe_backend {
        format!(
            "{}/v3/versions/fabric-loader/{}/{}/profile/json",
            base,
            urlencoding::encode(mc_version),
            urlencoding::encode(&loader_version)
        )
    } else {
        format!(
            "{}/v2/versions/loader/{}/{}/profile/json",
            base,
            urlencoding::encode(mc_version),
            urlencoding::encode(&loader_version)
        )
    };
    log(format!(
        "Downloading the {} profile {}",
        label, loader_version
    ));
    let mut profile: Value = serde_json::from_str(&http::get_text(&profile_url)?)
        .map_err(|e| format!("profile JSON: {}", e))?;

    if ornithe_backend {
        let libraries = profile.as_object_mut().and_then(|o| {
            o.entry("libraries".to_string())
                .or_insert(Value::Array(Vec::new()))
                .as_array_mut()
        });
        if let Some(libraries) = libraries {
            for (name, url) in ornithe_libraries() {
                if libraries.iter().any(|lib| string(lib, "name") == name) {
                    continue;
                }
                libraries.push(serde_json::json!({ "name": name, "url": url }));
            }
        }
    }

    let mut version_id = string(&profile, "id");
    if version_id.is_empty() {
        let prefix = if ornithe_backend && !legacy_fabric {
            "ornithe-fabric-loader-"
        } else {
            "fabric-loader-"
        };
        version_id = format!("{}{}-{}", prefix, loader_version, mc_version);
    }
    if profile
        .get("mainClass")
        .and_then(Value::as_str)
        .unwrap_or("")
        .is_empty()
    {
        profile.as_object_mut().map(|o| {
            o.insert(
                "mainClass".into(),
                Value::String("net.fabricmc.loader.impl.launch.knot.KnotClient".into()),
            )
        });
    }
    Ok((profile, version_id, label.to_string()))
}

fn current_os() -> &'static str {
    if cfg!(target_os = "macos") {
        "osx"
    } else {
        std::env::consts::OS
    }
}

fn native_classifiers() -> Vec<&'static str> {
    #[cfg(target_os = "windows")]
    {
        if cfg!(target_arch = "aarch64") {
            vec!["natives-windows-arm64", "natives-windows"]
        } else {
            vec!["natives-windows"]
        }
    }
    #[cfg(target_os = "macos")]
    {
        if cfg!(target_arch = "aarch64") {
            vec!["natives-macos-arm64", "natives-macos", "natives-osx"]
        } else {
            vec!["natives-macos", "natives-osx"]
        }
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        vec!["natives-linux"]
    }
}

fn rule_allows(library: &Value) -> bool {
    let rules = match library.get("rules") {
        Some(Value::Array(rules)) => rules,
        _ => return true,
    };
    let mut allowed = false;
    for rule in rules {
        if let Some(os) = rule.get("os") {
            let name = string(os, "name");
            let arch = string(os, "arch");
            if !name.is_empty() && name != current_os() {
                continue;
            }
            if !arch.is_empty()
                && !matches!(
                    arch.as_str(),
                    "x86_64" | "x86-64" | "amd64" | "aarch64" | "arm64" | "x86"
                )
            {
                continue;
            }
        }
        allowed = string(rule, "action") == "allow";
    }
    allowed
}

fn maven_library(library: &Value) -> Option<(String, PathBuf)> {
    let name = string(library, "name");
    let parts: Vec<&str> = name.split(':').collect();
    if parts.len() != 3 {
        return None;
    }
    let base = {
        let raw = string(library, "url");
        if raw.is_empty() {
            FABRIC_MAVEN.to_string()
        } else {
            format!("{}/", raw.trim_end_matches('/'))
        }
    };
    let relative = format!(
        "{}/{}/{}/{}-{}.jar",
        parts[0].replace('.', "/"),
        parts[1],
        parts[2],
        parts[1],
        parts[2]
    );
    Some((
        format!("{}{}", base, relative),
        paths::libraries_dir().join(&relative),
    ))
}

fn collect_libraries(documents: &[&Value]) -> (Vec<(String, PathBuf)>, Vec<PathBuf>, Vec<PathBuf>) {
    let mut downloads = Vec::new();
    let mut classpath = Vec::new();
    let mut natives = Vec::new();
    for document in documents {
        for library in array(document, "libraries") {
            if !rule_allows(library) {
                continue;
            }
            if library.get("downloads").is_none() {
                if let Some(job) = maven_library(library) {
                    downloads.push(job.clone());
                    classpath.push(job.1);
                }
                continue;
            }
            let downloads_node = library.get("downloads").unwrap();
            let artifact = downloads_node.get("artifact");
            if let Some(artifact) = artifact {
                let path = string(artifact, "path");
                let url = string(artifact, "url");
                if !path.is_empty() && !url.is_empty() {
                    let destination = paths::libraries_dir().join(&path);
                    downloads.push((url, destination.clone()));
                    classpath.push(destination);
                }
            }
            if let Some(classifiers) = downloads_node.get("classifiers") {
                for name in native_classifiers() {
                    let Some(classifier) = classifiers.get(name) else {
                        continue;
                    };
                    let path = string(classifier, "path");
                    let url = string(classifier, "url");
                    if path.is_empty() || url.is_empty() {
                        continue;
                    }
                    let destination = paths::libraries_dir().join(&path);
                    downloads.push((url, destination.clone()));
                    natives.push(destination);
                    break;
                }
            }
        }
    }
    let mut seen = HashSet::new();
    let mut unique = Vec::new();
    for (index, path) in classpath.iter().enumerate() {
        let parent = path.parent().and_then(Path::to_str).unwrap_or("");
        let artifact_dir = Path::new(parent)
            .parent()
            .and_then(Path::to_str)
            .unwrap_or("");
        let filename = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
        let classifier = if filename.contains("-natives-") {
            "|natives"
        } else {
            "|main"
        };
        let key = if artifact_dir.is_empty() {
            format!("{}{}", path.display(), classifier)
        } else {
            format!("{}{}", artifact_dir, classifier)
        };
        if !classpath[index + 1..].iter().any(|other| {
            let other_parent = other.parent().and_then(Path::to_str).unwrap_or("");
            let other_artifact = Path::new(other_parent)
                .parent()
                .and_then(Path::to_str)
                .unwrap_or("");
            let other_filename = other.file_name().and_then(|s| s.to_str()).unwrap_or("");
            let other_classifier = if other_filename.contains("-natives-") {
                "|natives"
            } else {
                "|main"
            };
            let other_key = if other_artifact.is_empty() {
                format!("{}{}", other.display(), other_classifier)
            } else {
                format!("{}{}", other_artifact, other_classifier)
            };
            other_key == key
        }) && seen.insert(key.clone())
        {
            unique.push(path.clone());
        }
    }
    (downloads, unique, natives)
}

fn extract_natives(archives: &[PathBuf], destination: &Path) -> Result<(), String> {
    if archives.is_empty() {
        return Ok(());
    }
    let _ = fs::remove_dir_all(destination);
    fs::create_dir_all(destination).map_err(|e| format!("natives directory: {}", e))?;
    for archive in archives {
        let file = fs::File::open(archive).map_err(|e| format!("natives archive: {}", e))?;
        let mut zip = zip::ZipArchive::new(file).map_err(|e| format!("natives zip: {}", e))?;
        for i in 0..zip.len() {
            let mut entry = zip.by_index(i).map_err(|e| e.to_string())?;
            let name = entry.name().to_string();
            if name.starts_with('/') || name.contains("..") {
                continue;
            }
            let target = destination.join(&name);
            if entry.is_dir() {
                let _ = fs::create_dir_all(&target);
            } else {
                paths::ensure_parent(&target);
                let mut out = fs::File::create(&target).map_err(|e| e.to_string())?;
                std::io::copy(&mut entry, &mut out).map_err(|e| e.to_string())?;
            }
        }
    }
    Ok(())
}

fn ensure_assets(
    vanilla: &Value,
    threads: usize,
    log: &(impl Fn(String) + Sync),
) -> Result<String, String> {
    let asset_index = vanilla
        .get("assetIndex")
        .ok_or("No asset index in version JSON")?;
    let index_id = string(asset_index, "id");
    let index_url = string(asset_index, "url");
    if index_id.is_empty() || index_url.is_empty() {
        return Err("Invalid asset index".into());
    }
    let index_path = paths::assets_dir()
        .join("indexes")
        .join(format!("{}.json", index_id));
    if !index_path.exists() {
        let body = http::get_text(&index_url)?;
        paths::write(&index_path, body.as_bytes()).map_err(|e| e.to_string())?;
    }
    let index: Value =
        serde_json::from_str(&fs::read_to_string(&index_path).map_err(|e| e.to_string())?)
            .map_err(|e| format!("asset index JSON: {}", e))?;
    let mut jobs = Vec::new();
    if let Some(objects) = index.get("objects").and_then(Value::as_object) {
        for object in objects.values() {
            let hash = string(object, "hash");
            if hash.len() < 4 {
                continue;
            }
            let destination = paths::assets_dir()
                .join("objects")
                .join(&hash[0..2])
                .join(&hash);
            if destination.exists() {
                continue;
            }
            jobs.push((
                format!(
                    "https://resources.download.minecraft.net/{}/{}",
                    &hash[0..2],
                    hash
                ),
                destination,
            ));
        }
    }
    log(format!(
        "Downloading {} assets (first run only)...",
        jobs.len()
    ));
    let _ = download_many(&jobs, log, "Assets", threads);
    Ok(index_id)
}

fn cache_path(instance: &Instance, config: &Config) -> PathBuf {
    let key = format!(
        // v2: plans now carry the loader's JVM flags (fixPackageAccess).
        "drift-launch-cache-v2|{}|{}|{}|{}",
        instance.name, instance.mc_version, instance.loader, config.java_path
    );
    paths::meta_dir()
        .join("launch-cache")
        .join(format!("{}.json", md5::hex(key.as_bytes())))
}

fn path_separator() -> &'static str {
    if cfg!(windows) {
        ";"
    } else {
        ":"
    }
}

fn load_cache(path: &Path, instance: &Instance, java: &str) -> Option<LaunchPlan> {
    let text = fs::read_to_string(path).ok()?;
    let plan: LaunchPlan = serde_json::from_str(&text).ok()?;
    if plan.format != "drift7"
        || plan.instance != instance.name
        || plan.version != instance.mc_version
        || plan.loader != instance.loader
        || plan.java != java
        || plan.library_count == 0
        || plan.id.is_empty()
        || plan.main_class.is_empty()
        || plan.asset_index_id.is_empty()
        || plan.classpath.is_empty()
    {
        return None;
    }
    let client = PathBuf::from(&plan.client_jar);
    if !client.is_file() || fs::metadata(&client).ok()?.len() == 0 {
        return None;
    }
    let index = paths::assets_dir()
        .join("indexes")
        .join(format!("{}.json", plan.asset_index_id));
    if !index.is_file() {
        return None;
    }
    let natives = PathBuf::from(&plan.natives_dir);
    if plan.has_natives && !natives.is_dir() {
        return None;
    }
    for entry in plan
        .classpath
        .split(path_separator())
        .filter(|s| !s.is_empty())
    {
        let path = PathBuf::from(entry);
        if !path.is_file() || fs::metadata(&path).ok()?.len() == 0 {
            return None;
        }
    }
    Some(plan)
}

fn prepare_plan(
    instance: &Instance,
    config: &Config,
    java: &str,
    log: &(impl Fn(String) + Sync),
) -> Result<LaunchPlan, String> {
    let vanilla = ensure_vanilla(&instance.mc_version, log)?;
    let (profile, version_id, label) =
        ensure_loader_profile(&instance.loader, &instance.mc_version, log)?;
    log("Downloading the Minecraft client...".into());

    let client_node = vanilla.get("downloads").and_then(|d| d.get("client"));
    let client_url = string(client_node.unwrap_or(&Value::Null), "url");
    let client_relative = {
        let raw = string(client_node.unwrap_or(&Value::Null), "path");
        if raw.is_empty() {
            format!("{}/{}.jar", version_id, version_id)
        } else {
            raw
        }
    };
    let client_jar = paths::libraries_dir().join(&client_relative);
    ensure_file(&client_url, &client_jar)?;

    log(format!(
        "Checking {} libraries...",
        array(&vanilla, "libraries").len() + array(&profile, "libraries").len()
    ));
    let (downloads, classpath, natives) = collect_libraries(&[&vanilla, &profile]);
    let workers = effective_workers(config);
    download_many(&downloads, log, "Libraries", workers)?;

    let natives_dir = paths::versions_dir().join(&version_id).join("natives");
    extract_natives(&natives, &natives_dir)?;
    let asset_index_id = ensure_assets(&vanilla, workers, log)?;

    // `arguments` is an object ({"jvm": [...], "game": [...]}), not an
    // array: reading it as an array silently dropped every loader flag.
    // Missing flags hurt Ornithe badly: without `fabric.fixPackageAccess`
    // Fabric never widens the package-private Minecraft fields, and 1.8.9
    // crashes with IllegalAccessError as soon as a server screen loads.
    let mut jvm_args: Vec<String> = profile
        .get("arguments")
        .and_then(|a| a.get("jvm"))
        .and_then(Value::as_array)
        .map(|list| {
            list.iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();
    if instance.loader == "ornithe" || instance.mc_version == "1.12.2" {
        let required = [
            "-Dfabric.fixPackageAccess=true".to_string(),
            format!("-Dfabric.gameVersion={}", instance.mc_version),
        ];
        for flag in required {
            if !jvm_args.iter().any(|arg| arg == &flag) {
                jvm_args.push(flag);
            }
        }
    }

    let mut classpath_text = classpath
        .into_iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join(path_separator());
    if !classpath_text.is_empty() {
        classpath_text.push_str(path_separator());
    }
    classpath_text.push_str(&client_jar.to_string_lossy());

    let main_class = {
        let from_profile = string(&profile, "mainClass");
        if from_profile.is_empty() {
            string(&vanilla, "mainClass")
        } else {
            from_profile
        }
    };
    let plan = LaunchPlan {
        format: "drift7".into(),
        instance: instance.name.clone(),
        version: instance.mc_version.clone(),
        loader: instance.loader.clone(),
        java: java.to_string(),
        id: version_id,
        main_class,
        asset_index_id,
        client_jar: client_jar.to_string_lossy().into_owned(),
        natives_dir: natives_dir.to_string_lossy().into_owned(),
        classpath: classpath_text,
        extra_args: Vec::new(),
        jvm_args,
        library_count: downloads.len(),
        has_natives: !natives.is_empty(),
    };
    let _ = label;
    let encoded = serde_json::to_string(&plan).map_err(|e| format!("launch cache JSON: {}", e))?;
    paths::write(&cache_path(instance, config), encoded.as_bytes())
        .map_err(|e| format!("launch cache: {}", e))?;
    log("Insta Launch cache ready".into());
    Ok(plan)
}

pub fn effective_workers(config: &Config) -> usize {
    let available = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1)
        .max(1);
    if config.worker_threads <= 0 {
        (available / 2).clamp(2, 4)
    } else {
        (config.worker_threads as usize).clamp(1, 16)
    }
}

fn configured_java(config: &Config) -> String {
    if config.java_path.trim().is_empty() {
        return java_for_version(&config.mc_version, &config.loader);
    }
    let path = PathBuf::from(config.java_path.trim());
    if path.is_dir() {
        let bin = path.join("bin/java");
        if bin.exists() {
            return bin.to_string_lossy().into_owned();
        }
        let direct = path.join("java");
        if direct.exists() {
            return direct.to_string_lossy().into_owned();
        }
    }
    if path.exists() {
        return path.to_string_lossy().into_owned();
    }
    java_for_version(&config.mc_version, &config.loader)
}

#[cfg(target_os = "windows")]
fn java_for_version(version: &str, loader: &str) -> String {
    let program_files =
        std::env::var("ProgramFiles").unwrap_or_else(|_| "C:\\Program Files".into());
    let mut candidates: Vec<String> = Vec::new();
    if version == "1.8.9" && loader == "ornithe" {
        candidates.push("C:\\Program Files\\Eclipse Adoptium\\jdk-25\\bin\\java.exe".into());
    }
    if matches!(version, "1.8.9" | "1.12.2" | "1.16.5") {
        candidates.push("C:\\Program Files\\Java\\jdk1.8.0_402\\bin\\java.exe".into());
    }
    if matches!(
        version,
        "1.18.2" | "1.19.2" | "1.19.4" | "1.20.1" | "1.20.4"
    ) {
        candidates.push(format!(
            "{}\\Eclipse Adoptium\\jdk-17\\bin\\java.exe",
            program_files
        ));
    }
    if matches!(version, "1.20.6" | "1.21.1" | "1.21.4" | "1.21.5") {
        candidates.push(format!(
            "{}\\Eclipse Adoptium\\jdk-21\\bin\\java.exe",
            program_files
        ));
    }
    candidates.push("java.exe".into());
    candidates
        .into_iter()
        .find(|c| Path::new(c).exists())
        .unwrap_or_else(|| "java.exe".into())
}

#[cfg(not(target_os = "windows"))]
fn java_for_version(version: &str, loader: &str) -> String {
    let candidate = if version == "1.8.9" && loader == "ornithe" {
        "/usr/lib/jvm/java-25-openjdk-amd64/bin/java"
    } else if matches!(version, "1.8.9" | "1.12.2" | "1.16.5") {
        "/usr/lib/jvm/java-8-openjdk-amd64/bin/java"
    } else if matches!(
        version,
        "1.18.2" | "1.19.2" | "1.19.4" | "1.20.1" | "1.20.4"
    ) {
        "/usr/lib/jvm/java-17-openjdk-amd64/bin/java"
    } else if matches!(version, "1.20.6" | "1.21.1" | "1.21.4" | "1.21.5") {
        "/usr/lib/jvm/java-21-openjdk-amd64/bin/java"
    } else {
        "/usr/bin/java"
    };
    if Path::new(candidate).exists() {
        return candidate.to_string();
    }
    if Path::new("/usr/bin/java").exists() {
        return "/usr/bin/java".to_string();
    }
    let prism = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_default()
        .join(".local/share/PrismLauncher/java/java-runtime-epsilon/bin/java");
    if prism.exists() {
        return prism.to_string_lossy().into_owned();
    }
    "/usr/bin/java".to_string()
}

fn warm_world_cache(instance: &Instance, log: &impl Fn(String)) {
    let root = instance.dir().join("saves");
    let budget = 256usize * 1024 * 1024;
    let mut buffer = vec![0u8; 1024 * 1024];
    let mut total = 0usize;
    let mut count = 0usize;
    fn walk(path: &Path, buffer: &mut [u8], count: &mut usize, total: &mut usize, budget: usize) {
        if *total >= budget {
            return;
        }
        let Ok(entries) = fs::read_dir(path) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(&path, buffer, count, total, budget);
                continue;
            }
            let extension = path.extension().and_then(|s| s.to_str()).unwrap_or("");
            if !matches!(extension, "mca" | "mcr" | "dat" | "nbt") {
                continue;
            }
            if let Ok(mut file) = fs::File::open(&path) {
                let read = file.read(buffer).unwrap_or(0);
                *total += read;
                *count += 1;
            }
            if *total >= budget {
                break;
            }
        }
    }
    walk(&root, &mut buffer, &mut count, &mut total, budget);
    if count > 0 {
        log(format!(
            "Fast chunk loading: {} world data files warmed",
            count
        ));
    }
}

fn system_libraries(instance: &Instance, classpath: &[String], client: &str) -> Option<PathBuf> {
    // 1.21.11 + fabric-api 0.141.x crash on startup when datafixerupper is
    // pre-classified on the app loader (TaggedChoice cannot be cast to the
    // fabric-dimensions extension), so those instances load everything through
    // the Knot loader like a normal Fabric installation.
    if instance.loader == "ornithe"
        || instance.mc_version == "1.12.2"
        || instance.mc_version == "1.21.11"
        || instance.mc_version.starts_with("26.")
    {
        return None;
    }
    let path = paths::data_dir().join("fabric-system-libs.txt");
    let body = classpath
        .iter()
        .filter(|entry| entry.as_str() != client)
        .cloned()
        .collect::<Vec<_>>()
        .join("\n");
    let _ = paths::write(&path, body.as_bytes());
    Some(path)
}

/// A brand-new instance stops on the "Narrator / accessibility" first-run
/// screen instead of the main menu, so `--server` never connects. Clear the
/// flag before every launch; the player can still turn the narrator on later.
fn clear_first_run_onboarding(instance: &Instance) {
    let path = instance.dir().join("options.txt");
    let text = fs::read_to_string(&path).unwrap_or_default();
    if text.contains("onboardAccessibility:false") {
        return;
    }
    let mut out = String::with_capacity(text.len() + 26);
    let mut replaced = false;
    for line in text.lines() {
        if line.starts_with("onboardAccessibility:") {
            out.push_str("onboardAccessibility:false\n");
            replaced = true;
        } else {
            out.push_str(line);
            out.push('\n');
        }
    }
    if !replaced {
        out.push_str("onboardAccessibility:false\n");
    }
    let _ = fs::write(&path, out);
}

fn mod_jar(filename: &str) -> Option<PathBuf> {
    let mut candidates = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            // Release bundle, debug target, and source-tree layouts.
            candidates.push(parent.join("mods").join(filename));
            candidates.push(parent.join("res/mods").join(filename));
            candidates.push(parent.join("../../res/mods").join(filename));
        }
    }
    candidates.push(PathBuf::from("res/mods").join(filename));
    candidates.push(paths::data_dir().join("mods").join(filename));
    candidates.into_iter().find(|path| path.is_file())
}

pub fn launch(
    instance: &Instance,
    config: &Config,
    log: impl Fn(String) + Send + Sync + 'static,
    prepare_only: bool,
    warm: bool,
) -> LaunchResult {
    launch_inner(instance, config, log, prepare_only, warm, None, None)
}

/// Splits "host:port" into the two `--server`/`--port` values. An address
/// without a port keeps the default 25565.
/// Minecraft dropped `--server`/`--port` in 23w14a (1.20.2): from there the
/// client only joins through `--quickPlayMultiplayer host:port`.
fn supports_quick_play(version: &str) -> bool {
    let mut parts = version
        .split(|c: char| !c.is_ascii_digit())
        .filter(|part| !part.is_empty())
        .map(|part| part.parse::<u32>().unwrap_or(0));
    let major = parts.next().unwrap_or(0);
    let minor = parts.next().unwrap_or(0);
    let patch = parts.next().unwrap_or(0);
    (major, minor, patch) >= (1, 20, 2)
}

fn split_address(address: &str) -> (String, String) {
    let trimmed = address.trim();
    match trimmed.rsplit_once(':') {
        Some((host, port)) if !host.is_empty() && port.chars().all(|c| c.is_ascii_digit()) => {
            (host.to_string(), port.to_string())
        }
        _ => (trimmed.to_string(), "25565".to_string()),
    }
}

/// Starts Minecraft with the standby bridge attached. The bridge jar is added
/// to Fabric/Ornithe through `-Dfabric.addMods` and never requires Fabric API.
/// Joins a server straight away (`--server`/`--port`), the way Lunar's
/// one-click "play on my server" button works.
pub fn launch_server(
    instance: &Instance,
    config: &Config,
    log: impl Fn(String) + Send + Sync + 'static,
    address: &str,
) -> LaunchResult {
    launch_inner(
        instance,
        config,
        log,
        false,
        false,
        None,
        Some(address.to_string()),
    )
}

pub fn launch_standby(
    instance: &Instance,
    config: &Config,
    log: impl Fn(String) + Send + Sync + 'static,
    bridge: Bridge,
) -> LaunchResult {
    launch_inner(instance, config, log, false, true, Some(bridge), None)
}

fn launch_inner(
    instance: &Instance,
    config: &Config,
    log: impl Fn(String) + Send + Sync + 'static,
    prepare_only: bool,
    warm: bool,
    bridge: Option<Bridge>,
    connect: Option<String>,
) -> LaunchResult {
    if config.username.trim().is_empty() {
        return LaunchResult::fail("Set a nickname in Settings");
    }
    // Fast Launch spawns background bakers that outlive this call, so the
    // logger becomes a shared, owned callback.
    let log_sink: crate::fast_cache::launch::Log = Arc::new(log);
    let log = {
        let sink = log_sink.clone();
        move |message: String| sink(message)
    };
    let java = configured_java(config);
    let cache = cache_path(instance, config);
    let plan = if config.insta_launch {
        match load_cache(&cache, instance, &java) {
            Some(plan) => {
                log("Insta Launch: cached classpath, online checks skipped".into());
                plan
            }
            None => match prepare_plan(instance, config, &java, &log) {
                Ok(plan) => plan,
                Err(error) => return LaunchResult::fail(error),
            },
        }
    } else {
        match prepare_plan(instance, config, &java, &log) {
            Ok(plan) => plan,
            Err(error) => return LaunchResult::fail(error),
        }
    };

    // Fast Launch: use the layered cache when it is ready, otherwise start a
    // background bake and launch the standard way.  Never blocks Play.
    // The "Prepare" button wants the bake to be finished when it returns, so
    // there we bake synchronously instead of spawning a background job.
    let fast = if prepare_only {
        if config.fast_launch && crate::fast_cache::supports(&instance.mc_version) {
            match crate::fast_cache::launch::bake_all(
                instance,
                Path::new(&plan.client_jar),
                &plan.asset_index_id,
                &paths::assets_dir(),
                &log_sink,
            ) {
                Ok((base, mods)) => log(format!(
                    "Fast Launch cache ready: base {} entries / {} pages, mods {} entries / {} pages",
                    base.entries, base.pages, mods.entries, mods.pages
                )),
                Err(error) => log(format!("Fast Launch cache failed: {}", error)),
            }
        }
        None
    } else {
        crate::fast_cache::launch::prepare_launch(
            instance,
            Path::new(&plan.client_jar),
            &plan.asset_index_id,
            &paths::assets_dir(),
            config,
            &log_sink,
        )
    };

    if prepare_only {
        log("Fast launch cache ready".into());
        return LaunchResult::ok(None);
    }

    let _ = fs::create_dir_all(instance.dir());
    let _ = fs::create_dir_all(instance.mods_dir());
    clear_first_run_onboarding(instance);
    if config.fast_chunks {
        warm_world_cache(instance, &log);
    }

    let ram = config.ram_mb.max(1024).min(32768);
    let xms = (ram / 4).clamp(512, 1024);
    log(format!(
        "JVM: G1GC client profile, Xmx{}M / Xms{}M",
        ram, xms
    ));
    let mut args: Vec<String> = vec![
        java.clone(),
        #[cfg(target_os = "linux")]
        "-Dorg.lwjgl.opengl.contextAPI=GLX".into(),
        format!("-Xmx{}M", ram),
        format!("-Xms{}M", xms),
        "-XX:+UseG1GC".into(),
        "-XX:+UnlockExperimentalVMOptions".into(),
        "-XX:MaxGCPauseMillis=200".into(),
        "-XX:G1NewSizePercent=20".into(),
        "-XX:G1MaxNewSizePercent=40".into(),
        "-XX:G1HeapRegionSize=8M".into(),
        "-XX:G1ReservePercent=20".into(),
        "-XX:G1MixedGCCountTarget=4".into(),
        "-XX:InitiatingHeapOccupancyPercent=15".into(),
        "-XX:G1MixedGCLiveThresholdPercent=90".into(),
        "-XX:G1RSetUpdatingPauseTimePercent=5".into(),
        "-XX:SurvivorRatio=32".into(),
        "-XX:+PerfDisableSharedMem".into(),
        "-Xss2M".into(),
    ];
    // LWJGL/GLFW requires the main thread on macOS.
    #[cfg(target_os = "macos")]
    args.push("-XstartOnFirstThread".into());
    if config.fast_chunks {
        args.push("-XX:+IgnoreUnrecognizedVMOptions".into());
        args.push("-XX:G1PeriodicGCInterval=0".into());
        args.push("-XX:+AlwaysPreTouch".into());
    }
    if config.active_cores > 0 || config.worker_threads > 0 {
        let hw = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1)
            .max(1);
        let cores = if config.active_cores > 0 {
            config.active_cores as usize
        } else {
            hw
        }
        .clamp(1, hw);
        let workers = if config.worker_threads > 0 {
            config.worker_threads as usize
        } else {
            (hw / 2).max(2)
        }
        .clamp(1, 16);
        args.push("-XX:+IgnoreUnrecognizedVMOptions".into());
        args.push(format!("-XX:ActiveProcessorCount={}", cores));
        args.push(format!("-XX:ParallelGCThreads={}", cores));
        args.push(format!("-XX:ConcGCThreads={}", (cores / 4).max(1)));
        args.push(format!("-XX:CICompilerCount={}", workers.clamp(2, 6)));
        log(format!(
            "Multi-core engine: {} cores, {} worker threads",
            cores, workers
        ));
    }
    args.extend(plan.jvm_args.clone());
    if let Some(fast) = fast.as_ref() {
        args.extend(fast.jvm_args());
    }

    let classpath_entries: Vec<String> = plan
        .classpath
        .split(path_separator())
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect();
    if let Some(path) = system_libraries(instance, &classpath_entries, &plan.client_jar) {
        args.push(format!("-Dfabric.systemLibraries=@{}", path.display()));
        log("Fabric: system libraries pre-classified for a faster start".into());
    } else {
        log("Full class transformation enabled for mod compatibility".into());
    }

    let mut extra_mods: Vec<PathBuf> = Vec::new();
    // A signed-in account must talk to the real Microsoft/Mojang services:
    // the offline redirect below would start the game as a cracked player
    // (no skin, no signed chat, "invalid session" on online servers).
    let premium = !config.access_token.is_empty();
    if config.insta_launch {
        if premium {
            log("Insta Launch: online services kept for the signed-in account".into());
        } else {
            args.extend([
                "-Dminecraft.api.env=custom".into(),
                "-Dminecraft.api.discovery.host=http://127.0.0.1:1".into(),
                "-Dminecraft.api.auth.host=http://127.0.0.1:1".into(),
                "-Dminecraft.api.account.host=http://127.0.0.1:1".into(),
                "-Dminecraft.api.session.host=http://127.0.0.1:1".into(),
                "-Dminecraft.api.services.host=http://127.0.0.1:1".into(),
            ]);
            log("Insta Launch: offline services, no online waits".into());
        }
        let candidate = mod_jar("drift-insta-1.0.0.jar");
        if let Some(path) = candidate {
            extra_mods.push(path);
            args.push(format!("-Ddrift.insta.dir={}", instance.dir().display()));
            args.push(if warm {
                "-Ddrift.insta.preload=true".into()
            } else {
                "-Ddrift.insta.fast=true".into()
            });
            log("Insta Launch: Drift protocol mod injected".into());
        } else {
            log("Insta Launch: mod jar not found, using OS-level window handling".into());
        }
        args.push("-XX:+IgnoreUnrecognizedVMOptions".into());
        args.push("-XX:+AlwaysPreTouch".into());
        log("Insta Launch: JVM agent environment variables ignored".into());
    }

    if let Some(bridge) = bridge.as_ref() {
        args.push(format!("-Dlauncher.port={}", bridge.port));
        args.push(format!("-Dlauncher.token={}", bridge.token));
        match mod_jar("noxil-standby-1.0.0.jar") {
            Some(path) => {
                extra_mods.push(path);
                log("Warm standby: localhost bridge injected".into());
            }
            None => log(
                "Warm standby: bridge jar missing, falling back to OS-level control only".into(),
            ),
        }
    }

    if !extra_mods.is_empty() {
        let list = extra_mods
            .iter()
            .map(|p| p.to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join(path_separator());
        args.push(format!("-Dfabric.addMods={}", list));
    }

    args.push(format!("-Djava.library.path={}", plan.natives_dir));
    args.push("-Dminecraft.launcher.brand=DriftClient".into());
    args.push("-Dminecraft.launcher.version=1.0".into());
    args.push("-cp".into());
    args.push(plan.classpath.clone());
    args.push(plan.main_class.clone());

    let uuid = if premium && !config.microsoft_uuid.is_empty() {
        config.microsoft_uuid.clone()
    } else {
        md5::offline_uuid(&config.username)
    };
    args.extend([
        "--username".into(),
        config.username.clone(),
        "--version".into(),
        plan.id.clone(),
        "--gameDir".into(),
        instance.dir().to_string_lossy().into_owned(),
        "--assetsDir".into(),
        paths::assets_dir().to_string_lossy().into_owned(),
        "--assetIndex".into(),
        plan.asset_index_id.clone(),
        "--uuid".into(),
        uuid,
        "--accessToken".into(),
        if premium {
            config.access_token.clone()
        } else {
            "0".into()
        },
        "--userType".into(),
        if premium {
            "msa".into()
        } else {
            "legacy".into()
        },
        "--versionType".into(),
        "release".into(),
    ]);
    args.extend(plan.extra_args.clone());
    if let Some(fast) = fast.as_ref() {
        args.extend(fast.game_args());
        log("Fast Launch: layered asset cache active".into());
    }

    if let Some(address) = connect.as_deref() {
        let (host, port) = split_address(address);
        if supports_quick_play(&instance.mc_version) {
            args.push("--quickPlayMultiplayer".into());
            args.push(format!("{}:{}", host, port));
        } else {
            args.push("--server".into());
            args.push(host);
            args.push("--port".into());
            args.push(port);
        }
        log(format!("Joining {}", address));
    }

    if instance.mc_version == "26.3" {
        args.push("--graphicsBackend".into());
        args.push("opengl".into());
    }

    let command_line = args.join(" ");
    let command_line = if premium {
        command_line.replace(&config.access_token, "<redacted>")
    } else {
        command_line
    };
    log(format!("Java command: {}", command_line));
    let mut command = Command::new(&java);
    command.args(&args[1..]);
    if cfg!(windows) {
        command.current_dir(instance.dir());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x0800_0000);
        }
    }
    if config.insta_launch {
        command.env_remove("JAVA_TOOL_OPTIONS");
        command.env_remove("_JAVA_OPTIONS");
        command.env_remove("JDK_JAVA_OPTIONS");
    }
    match command.spawn() {
        Ok(mut child) => {
            let pid = child.id();
            // Reap the game when it exits so the launcher can tell PLAY from
            // STOP without leaving a zombie process behind.
            std::thread::spawn(move || {
                let _ = child.wait();
            });
            log(format!("Minecraft started (PID {})", pid));
            if bridge.is_some() {
                LaunchResult::warm_ok(Some(pid))
            } else {
                LaunchResult::ok(Some(pid))
            }
        }
        Err(error) => {
            let message = format!("posix_spawn: {}", error);
            log(format!("Error: {}", message));
            LaunchResult::fail(message)
        }
    }
}
