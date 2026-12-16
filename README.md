# Noxil Launcher

Rust (egui) launcher for Minecraft with an integrated marketplace for capes.

## Build

```bash
cargo build --release
```

## Auto-update

On startup the launcher checks the configured GitHub repository for a newer
release and notifies the user. Set `NOXIL_UPDATE_REPO` (format `owner/repo`)
or edit `UPDATE_REPO` in `src/updater.rs`.

## License

All Rights Reserved. See LICENSE.
