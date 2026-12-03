# steam-diet

[![CI](https://github.com/kwaadrat/steam-diet/actions/workflows/ci.yml/badge.svg)](https://github.com/kwaadrat/steam-diet/actions/workflows/ci.yml)
[![Security](https://github.com/kwaadrat/steam-diet/actions/workflows/security.yml/badge.svg)](https://github.com/kwaadrat/steam-diet/actions/workflows/security.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

Zero-dependency **Steam & Steam Deck "Other" storage analyzer and orphan cleaner** (`compatdata` Proton prefixes & `shadercache`), available as a **Decky Loader plugin** for Gaming Mode and a **~355 KB standalone CLI binary** written in pure Rust `std` (`0` third-party crates).

Reclaim gigabytes of leftover Proton prefixes and shader caches from uninstalled games — without touching active games, Non-Steam shortcuts, or Steam Runtimes. Only Steam libraries listed in `libraryfolders.vdf` are scanned by default (pass `--scan-media` or `--path` to include unmounted/external paths).

| Reclaimable Junk View | Clean State |
| :---: | :---: |
| ![Steam Diet Decky UI](docs/decky-junk.png) | ![Steam Diet Clean](docs/decky-clean.png) |

## How to Use (Steam Deck — Decky Loader)

1. Switch to **Desktop Mode** and open **Konsole**.
2. Run the pinned installer (verifies `SHA256SUMS.txt` before extracting):
   ```sh
   curl -fsSL https://raw.githubusercontent.com/kwaadrat/steam-diet/v0.1.6/scripts/install-decky.sh | bash
   ```
3. Switch back to **Gaming Mode**.
4. Press `•••` (Quick Access Menu) -> **Decky** -> **Steam Diet**.
5. Check **Reclaimable Junk** on the storage bar and click **Free ...** (confirms before deleting anything).

## How to Use (CLI — Linux / Steam Deck / Windows)

Run a **read-only** scan without installing anything:

```sh
curl -sL https://github.com/kwaadrat/steam-diet/releases/download/v0.1.6/steam-diet-v0.1.6-linux-x86_64.tar.gz \
  | tar -xz -C /tmp && /tmp/steam-diet
```

Common commands:

```sh
# Read-only scan of all Steam libraries (internal + SD cards + Flatpak)
steam-diet

# List only orphaned compatdata & shadercache directories
steam-diet --orphans

# Preview exactly what would be deleted (no disk writes)
steam-diet --clean --dry-run

# Delete orphaned directories (interactive [y/N] prompt)
steam-diet --clean

# Non-interactive clean (for scripts)
steam-diet --clean --yes

# Restrict clean to specific AppIDs
steam-diet --clean --yes --appids 9999999

# Also scan /run/media/* paths not listed in libraryfolders.vdf
steam-diet --scan-media

# JSON output (used by the Decky backend)
steam-diet --json

# Explicit Steam library path
steam-diet --path /run/media/deck/SDCard/SteamLibrary
```

## Safety Guarantees

- **Protects Non-Steam Shortcuts:** Steam generates 32-bit shortcut AppIDs with bit 31 set (`>= 0x80000000`) for Non-Steam games (`shortcuts.vdf`, Heroic, Lutris). Since they have no `appmanifest_*.acf`, `steam-diet` marks them as `NON-STEAM` and never flags them as orphans.
- **Protects Steam Runtimes & Proton:** built-in runtime AppIDs (`228980`, `1070560`, `1391110`, `1628350`, Proton versions) are marked `RUNTIME` and never deleted.
- **Symlink-safe (`dosdevices/z: -> /`):** uses `symlink_metadata` during recursive size calculation so Wine/Proton drive symlinks never traverse the host filesystem.
- **Read-only by default:** nothing is ever deleted unless `--clean` is passed or confirmed in the Decky modal.
- **Zero crates, zero telemetry:** pure Rust `std`, no network calls, no tracking.

## FAQ

**Will cleaning delete my game saves?**
- `shadercache` only stores compiled GPU shaders (always safe to delete; Steam regenerates them on demand).
- `compatdata/<appid>` holds the Wine/Proton prefix for an uninstalled game. If a game does **not** support Steam Cloud, its local saves may live inside `compatdata/<appid>/pfx/drive_c/`. Always check `steam-diet --orphans` or the **Orphaned Junk** list before cleaning.

**Does this modify SteamOS read-only root?**
No. Both the CLI binary and the Decky plugin live strictly in user space (`~/homebrew/plugins/steam-diet`).

## Build from Source

```sh
cargo build --release
```

## License

MIT — see [LICENSE](LICENSE).
