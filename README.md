# steam-diet

[![CI](https://github.com/kwaadrat/steam-diet/actions/workflows/ci.yml/badge.svg)](https://github.com/kwaadrat/steam-diet/actions/workflows/ci.yml)
[![Security](https://github.com/kwaadrat/steam-diet/actions/workflows/security.yml/badge.svg)](https://github.com/kwaadrat/steam-diet/actions/workflows/security.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

Zero-dependency **Steam & Steam Deck "Other" storage analyzer and orphan cleaner** (`compatdata` Proton prefixes & `shadercache`), written in pure Rust `std` (~355 KB static binary, `0` third-party crates).

Reclaim gigabytes of leftover Proton prefixes and shader caches left behind after uninstalling games — without touching active games, Steam Runtimes, or SD cards.

## Steam Deck Quick Start (Zero Install, No `sudo`)

Switch to **Desktop Mode**, open **Konsole**, and run a read-only scan:

```sh
curl -sL https://github.com/kwaadrat/steam-diet/releases/latest/download/steam-diet-v0.1.1-linux-x86_64.tar.gz \
  | tar -xz -C /tmp && /tmp/steam-diet --orphans
```

Nothing is deleted until you explicitly run `--clean`.

## Why Not a Random Bash Script?

| Check | Random `rm` script | `steam-diet` |
| :--- | :--- | :--- |
| Reads `libraryfolders.vdf` + `appmanifest_*.acf` | Rarely | Yes (all libraries + Flatpak + Deck SD cards) |
| Protects Steam Linux Runtime & Proton AppIDs | No | Yes (`228980`, `1070560`, `1391110`, `1628350`, Proton) |
| Symlink-safe (`dosdevices/z: -> /`) | Often breaks `du` | Uses `symlink_metadata`, never follows prefix symlinks |
| Dry-run & JSON output for automation | No | `--clean --dry-run` & `--json` |
| External dependencies / CVEs | N/A | **0 crates**, single ~355 KB binary |

## Usage

```sh
# Read-only scan of all Steam libraries (internal + SD cards + Flatpak)
steam-diet

# List only orphaned compatdata & shadercache directories
steam-diet --orphans

# Preview exactly what would be deleted without touching disk
steam-diet --clean --dry-run

# Delete orphaned directories (interactive [y/N] confirmation)
steam-diet --clean

# Non-interactive clean (for scripts)
steam-diet --clean --yes

# JSON report (for scripts, dashboards, or Decky plugins)
steam-diet --orphans --json

# Scan a custom Steam library path
steam-diet --path /run/media/deck/SDCard/SteamLibrary
```

## FAQ

**Will `--clean` delete my game saves?**
- `shadercache` only contains compiled GPU shaders (always safe to delete; Steam rebuilds them if needed).
- `compatdata/<appid>` is the Wine/Proton prefix for an uninstalled game. If a game does **not** use Steam Cloud, its local save files may still live inside `compatdata/<appid>/pfx/drive_c/`. Run `steam-diet --orphans` or `--clean --dry-run` first to inspect paths before deleting.

**Does this modify SteamOS read-only root?**
No. `steam-diet` is a single self-contained binary with zero runtime dependencies.

## Build from Source

```sh
cargo build --release
```

Release profile (`opt-level = "z"`, `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`, `strip = "symbols"`).

## License

MIT — see [LICENSE](LICENSE).
