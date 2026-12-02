# steam-diet

[![CI](https://github.com/kwaadrat/steam-diet/actions/workflows/ci.yml/badge.svg)](https://github.com/kwaadrat/steam-diet/actions/workflows/ci.yml)
[![Security](https://github.com/kwaadrat/steam-diet/actions/workflows/security.yml/badge.svg)](https://github.com/kwaadrat/steam-diet/actions/workflows/security.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

Zero-dependency **Steam & Steam Deck "Other" storage analyzer and orphan cleaner** (`compatdata` Proton prefixes & `shadercache`), available both as a **Decky Loader plugin** (Gaming Mode) and a **~355 KB standalone CLI binary** written in pure Rust `std`.

## Steam Deck Plugin (Decky Loader) — 1-Liner Install

Switch to **Desktop Mode**, open **Konsole**, and run:

```sh
curl -fsSL https://raw.githubusercontent.com/kwaadrat/steam-diet/main/scripts/install-decky.sh | bash
```

Then switch back to **Gaming Mode**, press `•••` -> **Decky** -> **Steam Diet**.

## CLI Quick Start (No Install, No `sudo`)

```sh
curl -sL https://github.com/kwaadrat/steam-diet/releases/download/v0.1.3/steam-diet-v0.1.3-linux-x86_64.tar.gz \
  | tar -xz -C /tmp && /tmp/steam-diet --orphans
```

Nothing is deleted until you explicitly run `--clean` (or confirm in the Decky modal).

## Why Not a Random Bash Script?

| Check | Random `rm` script | `steam-diet` |
| :--- | :--- | :--- |
| Reads `libraryfolders.vdf` + `appmanifest_*.acf` | Rarely | Yes (all libraries + Flatpak + Deck SD cards) |
| Protects Steam Linux Runtime & Proton AppIDs | No | Yes (`228980`, `1070560`, `1391110`, `1628350`, Proton) |
| Symlink-safe (`dosdevices/z: -> /`) | Often breaks `du` | Uses `symlink_metadata`, never follows prefix symlinks |
| Dry-run & JSON output for automation | No | `--clean --dry-run` & `--json` |
| External dependencies / CVEs | N/A | **0 crates**, single ~355 KB binary |

## CLI Usage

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
No. Both the CLI binary and the Decky plugin live strictly in user space (`~/homebrew/plugins/steam-diet`).

## Build from Source

```sh
cargo build --release
```

Release profile (`opt-level = "z"`, `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`, `strip = "symbols"`).

## License

MIT — see [LICENSE](LICENSE).
