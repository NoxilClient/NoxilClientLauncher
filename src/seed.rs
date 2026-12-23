use crate::instance::Instance;
use crate::{home, http, log_line, modrinth, paths, Level, Logs};
use std::path::PathBuf;
pub const JAR_26_3: &str =
    "Scaricati/NoxilClient-26.3-fabric/NoxilClient/build/libs/noxilclient-26.3.jar";
pub const JAR_1_8_9: &str =
    "Scaricati/NoxilClient-1.8.9-ornithe/NoxilClient/build/libs/noxilclient-1.8.9-1.0.0.jar";
pub const JAR_1_21_11: &str =
    "Scaricati/NoxilClient-1.21.11-fabric/NoxilClient/build/libs/noxilclient-1.21.11-1.0.0.jar";
pub const JAR_1_7_10: &str = "Scaricati/glacier-client/noxil-1.7.10/noxil-1.7.10.jar";

fn supported_version(version: &str) -> bool {
    matches!(version, "26.3" | "1.21.11" | "1.8.9" | "1.7.10")
}

fn jar_store(version: &str) -> PathBuf {
    let dir = paths::data_dir().join("jars");
    let _ = std::fs::create_dir_all(&dir);
    dir.join(format!("noxil-{}.jar", version))
}

/// The launcher keeps its own copy of every Noxil jar, so the luka launcher
/// moving files around (…jar -> …jar.bak) can never break an instance.
fn bundled_jar(version: &str) -> Option<PathBuf> {
    let stored = jar_store(version);
    let base = match version {
        "26.3" => home().join(JAR_26_3),
        "1.21.11" => home().join(JAR_1_21_11),
        "1.8.9" => home().join(JAR_1_8_9),
        "1.7.10" => home().join(JAR_1_7_10),
        _ => return None,
    };
    let mut candidates = vec![
        base.clone(),
        PathBuf::from(format!("{}.bak", base.display())),
    ];
    if version == "26.3" {
        candidates
            .push(home().join("Scaricati/glacier-client/luka-noxil-26.3/build/noxil-26.3.jar"));
    }
    let source = candidates.into_iter().find(|candidate| candidate.is_file());
    let Some(source) = source else {
        return stored.is_file().then_some(stored);
    };
    // The stored copy is refreshed whenever the build is newer. Without this
    // check a rebuilt client would never reach the instances: the first copy
    // made months ago would win forever.
    let stale = match (
        std::fs::metadata(&stored).and_then(|meta| meta.modified()),
        std::fs::metadata(&source).and_then(|meta| meta.modified()),
    ) {
        (Ok(old), Ok(new)) => new > old,
        _ => true,
    };
    if stale && std::fs::copy(&source, &stored).is_err() {
        return Some(source);
    }
    Some(if stored.is_file() { stored } else { source })
}

/// Managed mods for a Minecraft version. The performance set every new
/// instance starts with. Modern versions get the classic Fabric FPS roster;
/// 1.8.9 uses the Ornithe stack around Argentum and the bundled Astatine jar.
fn renderer_set(version: &str) -> Vec<&'static str> {
    if version == "1.7.10" {
        return Vec::new();
    }
    if version == "26.3" || version == "1.21.11" {
        return vec![
            "AANobbMI", // sodium
            "P7dR8mSH", // fabric api
            "gvQqBUqZ", // lithium
            "uXXizFIs", // ferrite core
            "fQEb0iXm", // krypton
            "5ZwdcRci", // immediatelyfast
            "51shyZVL", // more culling
            "NNAgCjsB", // entity culling
            "LQ3K71Q1", // dynamic fps
            "g96Z4WVZ", // badoptimizations
            "VSNURh3q", // c2me
            "wnEe9KBa", // very many players
            "Ps1zyz6x", // scalablelux
            "9s6osm5g", // cloth config
            "1eAoo2KR", // yacl
            "TjSm1wrD", // modernfix (mVUS build for 26.3 / 1.21.11)
        ];
    }
    vec![
        "QRMV06RW", // argentum
        "Tc8Lbsu7", // argentum extras
        "z4ctq7MO", // cera
        "lpiIRiAZ", // legacy lwjgl3
        "EHGtwpJv", // ornithe standard libraries
        "9CJED7xi", // legacy fabric api
    ]
}

/// Jar name fragments of the mods above, so the old copies are cleaned up.

fn managed_prefix(name: &str) -> bool {
    let lower = name.to_lowercase();
    [
        "noxil-",
        "argentum",
        "cera-",
        "legacy-lwjgl3",
        "pylon-",
        "astatine",
        "fabric-language-kotlin",
        "customsky",
        "customcolors",
        "ornithe-standard-libraries",
        "legacy-fabric-api",
        "fabric-api",
        "sodium",
        "lithium",
        "krypton",
        "ferritecore",
        "dynamic-fps",
        "dynamic_fps",
        "immediatelyfast",
        "moreculling",
        "entityculling",
        "badoptimizations",
        "c2me-",
        "vmp-fabric",
        "scalablelux",
        "frametothetrash",
        "cloth-config",
        "yet_another_config_lib",
        "modernfix",
    ]
    .iter()
    .any(|prefix| lower.starts_with(prefix))
}

/// Mods the launcher ships itself, embedded in the binary so a fresh install
/// always has them. One jar per Minecraft version, built from the same sources.
fn bundled_mods(version: &str, renderer: &str) -> &'static [(&'static str, &'static [u8])] {
    match (version, renderer) {
        ("1.21.11", _) => &[(
            "frametothetrash-1.1.0-1.21.11.jar",
            include_bytes!("../assets/mods/frametothetrash-1.21.11.jar"),
        )],
        ("26.3", _) => &[(
            "frametothetrash-1.1.0-26.3.jar",
            include_bytes!("../assets/mods/frametothetrash-26.3.jar"),
        )],
        // Astatine is the optional Vulkan renderer for 1.8.9 and Ornithe.
        ("1.8.9", "vulkan") => &[(
            "astatine-0.1.0+mc1.8.9.jar",
            include_bytes!("../assets/mods/astatine-1.8.9.jar"),
        )],
        _ => &[],
    }
}

/// Copies the modified Noxil jar and installs the managed mod set for the instance.
pub fn seed_instance(inst: &Instance, logs: &Logs) -> Result<(), String> {
    std::fs::create_dir_all(inst.mods_dir()).ok();
    // Fast launch: nothing to do when this instance already holds this set.
    let marker = inst.dir().join(".noxil-content.json");
    // The marker skips the mod downloads only: the Noxil jar is still checked
    // below, so a rebuilt menu reaches instances that were seeded already.
    let mut fresh = false;
    if let Ok(text) = std::fs::read_to_string(&marker) {
        if let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) {
            let same_version =
                value.get("version").and_then(|v| v.as_str()) == Some(inst.mc_version.as_str());
            // A marker written by the old renderer picker still names a
            // renderer: re-seed once so the leftover Vulkan mods get dropped.
            let same_renderer = value
                .get("renderer")
                .and_then(|value| value.as_str())
                .map(|renderer| renderer.eq_ignore_ascii_case(&inst.renderer))
                .unwrap_or(false);
            fresh = same_version && same_renderer;
        }
    }
    if !supported_version(&inst.mc_version) {
        log_line(
            logs,
            Level::Warn,
            format!("The Noxil jar only exists for 1.7.10, 1.8.9, 1.21.11 and 26.3 (this instance is {})", inst.mc_version),
        );
        return Ok(());
    }

    let mut keep: Vec<String> = Vec::new();
    match bundled_jar(&inst.mc_version) {
        Some(jar) => {
            let name = jar
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| "noxil.jar".into());
            keep.push(name.clone());
            let destination = inst.mods_dir().join(&name);
            // Refresh the jar when the launcher's copy is newer, so a rebuilt
            // menu reaches instances that already hold an older jar.
            let stale = match (std::fs::metadata(&destination), std::fs::metadata(&jar)) {
                (Ok(dst), Ok(src)) => {
                    dst.len() != src.len() || dst.modified().ok() < src.modified().ok()
                }
                _ => true,
            };
            if stale {
                match std::fs::copy(&jar, &destination) {
                    Ok(_) => log_line(
                        logs,
                        Level::Ok,
                        format!("Noxil jar installed for {}", inst.mc_version),
                    ),
                    Err(error) => log_line(
                        logs,
                        Level::Warn,
                        format!("Noxil jar copy failed: {}", error),
                    ),
                }
            }
        }
        None => log_line(
            logs,
            Level::Warn,
            format!("No Noxil jar available for {}", inst.mc_version),
        ),
    }

    // The bundled renderer and display-update helper for supported versions.
    for (name, bytes) in bundled_mods(&inst.mc_version, &inst.renderer) {
        keep.push((*name).to_string());
        let destination = inst.mods_dir().join(name);
        let stale = match std::fs::metadata(&destination) {
            Ok(meta) => meta.len() as usize != bytes.len(),
            Err(_) => true,
        };
        if !stale {
            continue;
        }
        match std::fs::write(&destination, bytes) {
            Ok(_) => log_line(logs, Level::Ok, format!("Installed {}", name)),
            Err(error) => log_line(
                logs,
                Level::Warn,
                format!("{} write failed: {}", name, error),
            ),
        }
    }

    if fresh {
        return Ok(());
    }

    for project in renderer_set(&inst.mc_version) {
        let file = match modrinth::latest_file(project, &inst.mc_version, &inst.loader) {
            Ok(file) => file,
            Err(error) => {
                log_line(logs, Level::Warn, format!("{}: {}", project, error));
                continue;
            }
        };
        keep.push(file.filename.clone());
        let destination = inst.mods_dir().join(&file.filename);
        if destination.is_file() {
            continue;
        }
        log_line(logs, Level::Info, format!("Downloading {}", file.filename));
        let logger = logs.clone();
        let name = file.filename.clone();
        let result = http::download(&file.url, &destination, |done, total| {
            if total > 0 && done == total {
                log_line(&logger, Level::Ok, format!("Installed {}", name));
            }
        });
        if let Err(error) = result {
            log_line(
                logs,
                Level::Warn,
                format!("{} download failed: {}", file.filename, error),
            );
        }
    }

    // Drop managed mods that belong to another version.
    if let Ok(entries) = std::fs::read_dir(inst.mods_dir()) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let lower = name.to_lowercase();
            // Old Noxil builds (for example a leftover noxilclient-26.3.jar from a
            // manual install) load beside the managed jar and show the old menu and
            // old cosmetic renderer. Treat every noxil*.jar as managed so duplicates go.
            let noxil_dup = lower.starts_with("noxil") && lower.ends_with(".jar");
            if !name.ends_with(".jar") || !(managed_prefix(&name) || noxil_dup) {
                continue;
            }
            if keep.iter().any(|kept| *kept == name) {
                continue;
            }
            if std::fs::remove_file(entry.path()).is_ok() {
                log_line(logs, Level::Info, format!("Removed {}", name));
            }
        }
    }
    let body = serde_json::json!({ "version": inst.mc_version, "renderer": inst.renderer });
    let _ = paths::write(&marker, body.to_string().as_bytes());
    Ok(())
}

