# steam-diet

[![CI](https://github.com/kwaadrat/steam-diet/actions/workflows/ci.yml/badge.svg)](https://github.com/kwaadrat/steam-diet/actions/workflows/ci.yml)
[![Security](https://github.com/kwaadrat/steam-diet/actions/workflows/security.yml/badge.svg)](https://github.com/kwaadrat/steam-diet/actions/workflows/security.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

Zero-dependency Steam & Steam Deck `compatdata` (Proton prefixes) and `shadercache` analyzer and orphan cleaner written in pure Rust `std`.

## Why

Uninstalling games on Steam / Steam Deck often leaves behind gigabytes of orphaned Proton prefixes (`steamapps/compatdata/<appid>`) and shader caches (`steamapps/shadercache/<appid>`). `steam-diet` parses `libraryfolders.vdf` and `appmanifest_*.acf` across all configured Steam libraries (including Flatpak and SD cards) and reports exactly what is active, what is a protected Steam Runtime/Proton tool, and how much space is reclaimable.

## Safety Guarantees

- **Read-only by default:** running `steam-diet` never deletes anything unless `--clean` is explicitly passed.
- **Symlink-safe (`dosdevices/z:`):** uses `symlink_metadata` so Proton symlinks pointing outside the prefix (such as `dosdevices/z: -> /`) are never traversed during size calculation.
- **Protected runtimes:** built-in Proton and Steam Linux Runtime AppIDs (`228980`, `1070560`, `1391110`, `1628350`, Proton versions) are never flagged as orphans.
- **Zero external crates:** `0` third-party dependencies, `0` network calls, `0` telemetry.

## Usage

```sh
# Scan all Steam libraries and print size breakdown
steam-diet

# Show only orphaned compatdata / shadercache entries
steam-diet --orphans

# Preview orphan deletion without touching disk
steam-diet --clean --dry-run

# Clean orphaned directories (interactive prompt, or -y for scripts)
steam-diet --clean
steam-diet --clean --yes

# Machine-readable JSON output
steam-diet --orphans --json

# Explicit Steam library root
steam-diet --path /run/media/mmcblk0p1/SteamLibrary
```

## Build

```sh
cargo build --release
```

Release profile (`opt-level = "z"`, `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`, `strip = "symbols"`).

## License

MIT — see [LICENSE](LICENSE).
