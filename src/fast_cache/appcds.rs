//! AppCDS / dynamic CDS archive helpers.
//!
//! The archive is *not* required for Fast Launch: when it is missing the
//! launcher passes `-XX:+AutoCreateSharedArchive`, so the first normal run
//! writes `client.jsa` on exit and every later run maps it.  `generate_jsa`
//! exists for the "Prepare fast launch" button and for tests; it runs the
//! tiny `CdsWarmup` main class from the client jar, which loads the expensive
//! Minecraft classes and exits immediately.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::instance::Instance;
use crate::paths;

/// One archive per version + loader.  The classpath and JVM flags must match
/// the real launch, which is why the file is not shared between instances.
pub fn jsa_path(instance: &Instance) -> PathBuf {
    let dir = paths::meta_dir().join("cds");
    let _ = std::fs::create_dir_all(&dir);
    dir.join(format!(
        "client-{}-{}.jsa",
        sanitize(&instance.mc_version),
        sanitize(&instance.loader)
    ))
}

/// `-XX:SharedArchiveFile` plus `-XX:+AutoCreateSharedArchive`.
///
/// `AutoCreateSharedArchive` was added in JDK 19; it creates/updates the
/// archive when it is missing or when the classpath changed, and silently
/// falls back to no sharing when the archive cannot be used.  Minecraft
/// 1.21.11 / 26.3 ship with Java 21/25, so the flag is safe there.
pub fn static_args(jsa: &Path) -> Vec<String> {
    vec![
        "-XX:+IgnoreUnrecognizedVMOptions".to_string(),
        "-XX:+AutoCreateSharedArchive".to_string(),
        format!("-XX:SharedArchiveFile={}", jsa.display()),
    ]
}

/// Only add a pre-existing archive; used when we do not want the JDK to spend
/// time writing one on exit (e.g. a throwaway first run).
pub fn read_only_arg(jsa: &Path) -> Option<String> {
    let valid = jsa.is_file() && std::fs::metadata(jsa).map(|m| m.len() > 0).unwrap_or(false);
    valid.then(|| format!("-XX:SharedArchiveFile={}", jsa.display()))
}

/// Run `java -XX:ArchiveClassesAtExit=client.jsa ... CdsWarmup` and wait for
/// the JVM to exit.  This is a helper for an explicit "prepare" action, not
/// the Play path: on Play the archive is created by AutoCreateSharedArchive
/// without delaying startup.
pub fn generate_jsa(
    java: &str,
    classpath: &str,
    natives_dir: &str,
    jsa: &Path,
) -> Result<(), String> {
    if let Some(parent) = jsa.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("{}: {}", parent.display(), error))?;
    }
    let tmp = jsa.with_extension("jsa.tmp");
    let _ = std::fs::remove_file(&tmp);

    let output = Command::new(java)
        .arg(format!("-XX:ArchiveClassesAtExit={}", tmp.display()))
        .arg(format!("-Djava.library.path={}", natives_dir))
        .arg("-Dfastcache.cdsWarmup=true")
        .arg("-Xshare:auto")
        .arg("-cp")
        .arg(classpath)
        .arg("com.noxil.client.fastcache.CdsWarmup")
        .stdin(Stdio::null())
        .output()
        .map_err(|error| format!("java: {}", error))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!(
            "CDS warmup failed ({}): {}",
            output.status,
            stderr.lines().take(12).collect::<Vec<_>>().join(" | ")
        ));
    }
    std::fs::rename(&tmp, jsa).map_err(|error| format!("{}: {}", jsa.display(), error))?;
    Ok(())
}

/// Background variant so the UI never freezes while the JVM warms classes.
pub fn generate_jsa_async(
    java: String,
    classpath: String,
    natives_dir: String,
    jsa: PathBuf,
    log: crate::fast_cache::launch::Log,
) {
    std::thread::Builder::new()
        .name("fastcache-cds".into())
        .spawn(
            move || match generate_jsa(&java, &classpath, &natives_dir, &jsa) {
                Ok(()) => log(format!(
                    "Fast Launch: AppCDS archive ready ({})",
                    jsa.display()
                )),
                Err(error) => log(format!("Fast Launch: AppCDS skipped: {}", error)),
            },
        )
        .ok();
}

fn sanitize(raw: &str) -> String {
    raw.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect()
}
