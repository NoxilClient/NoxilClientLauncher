use notify::{Event, EventKind, RecursiveMode, Watcher};
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::sync::Arc;
use std::time::Duration;

/// Watch `/mods` in the background and call `on_change` once the burst of file
/// system events settles.  The callback is responsible for regenerating only
/// `mods_patch.bin`; this module never touches the base cache.
pub fn watch_mods<F>(mods_dir: &Path, on_change: F) -> Result<(), String>
where
    F: Fn() + Send + Sync + 'static,
{
    if !mods_dir.is_dir() {
        return Err(format!("{} is not a directory", mods_dir.display()));
    }
    let mods_dir = mods_dir.to_path_buf();
    let callback = Arc::new(on_change);
    let (tx, rx) = mpsc::channel::<notify::Result<Event>>();
    let mut watcher = notify::recommended_watcher(move |result| {
        let _ = tx.send(result);
    })
    .map_err(|error| format!("mod watcher: {}", error))?;
    watcher
        .watch(&mods_dir, RecursiveMode::NonRecursive)
        .map_err(|error| format!("watch {}: {}", mods_dir.display(), error))?;

    std::thread::Builder::new()
        .name("fastcache-mods-watch".into())
        .spawn(move || {
            // Keep the watcher alive for as long as the thread runs.
            let _watcher = watcher;
            loop {
                let Ok(result) = rx.recv() else {
                    return;
                };
                let Ok(event) = result else {
                    continue;
                };
                if !is_relevant(&event) {
                    continue;
                }
                // Debounce: wait until the user stops dropping/removing jars.
                loop {
                    match rx.recv_timeout(Duration::from_millis(600)) {
                        Ok(Ok(event)) => {
                            if is_relevant(&event) {
                                continue;
                            }
                        }
                        Ok(Err(_)) => {}
                        Err(mpsc::RecvTimeoutError::Timeout) => break,
                        Err(mpsc::RecvTimeoutError::Disconnected) => return,
                    }
                }
                callback();
            }
        })
        .map_err(|error| format!("mod watcher thread: {}", error))?;
    Ok(())
}

fn is_relevant(event: &Event) -> bool {
    if !matches!(
        event.kind,
        EventKind::Create(_) | EventKind::Modify(_) | EventKind::Remove(_) | EventKind::Any
    ) {
        return false;
    }
    event.paths.iter().any(|path| {
        path.extension()
            .and_then(|extension| extension.to_str())
            .map(|extension| {
                extension.eq_ignore_ascii_case("jar") || extension.eq_ignore_ascii_case("zip")
            })
            .unwrap_or(false)
    })
}

/// The watcher uses a raw callback; this helper keeps the launcher's logging
/// signature out of the module and makes it easy to test the watcher in a
/// small binary.
pub fn mod_files(mods_dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(mods_dir) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.is_file()
                && path
                    .extension()
                    .and_then(|extension| extension.to_str())
                    .map(|extension| {
                        extension.eq_ignore_ascii_case("jar")
                            || extension.eq_ignore_ascii_case("zip")
                    })
                    .unwrap_or(false)
        })
        .collect();
    files.sort();
    files
}
