use crate::vdf::{parse_app_manifest, parse_library_folders};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryKind {
    CompatData,
    ShaderCache,
}

impl EntryKind {
    pub fn as_str(self) -> &'static str {
        match self {
            EntryKind::CompatData => "compatdata",
            EntryKind::ShaderCache => "shadercache",
        }
    }
}

#[derive(Debug, Clone)]
pub struct CacheEntry {
    pub appid: u64,
    pub name: String,
    pub kind: EntryKind,
    pub path: PathBuf,
    pub bytes: u64,
    pub orphaned: bool,
    pub protected_runtime: bool,
    pub non_steam: bool,
}

/// Steam sets bit 31 (`0x8000_0000`) on generated Non-Steam shortcut AppIDs (`shortcuts.vdf`).
/// Those never have `appmanifest_*.acf`, so we must never flag them as orphaned Steam games.
fn is_non_steam_shortcut(appid: u64) -> bool {
    appid >= 0x8000_0000
}

/// Core Steamworks / Proton / Steam Linux Runtime AppIDs that should never be treated as orphans.
fn is_protected_runtime(appid: u64) -> bool {
    matches!(
        appid,
        228980      // Steamworks Common Redistributables
        | 1070560   // Steam Linux Runtime 1.0 (scout)
        | 1391110   // Steam Linux Runtime 2.0 (soldier)
        | 1628350   // Steam Linux Runtime 3.0 (sniper)
        | 1493710   // Proton Experimental
        | 2805730   // Proton 9.0
        | 2348590   // Proton 8.0
        | 1887720   // Proton 7.0
        | 1580130   // Proton 6.3
        | 1420170   // Proton 5.13
        | 1245040   // Proton 5.0
        | 1113280   // Proton 4.11
        | 961940    // Proton 3.16
        | 858280 // Proton 3.7
    )
}

/// Discover default Steam root directories for the current OS.
/// External media mounts are only scanned when `include_external` is true;
/// otherwise Steam's own `libraryfolders.vdf` is the source of truth.
pub fn discover_steam_roots(explicit_path: Option<&Path>, include_external: bool) -> Vec<PathBuf> {
    let _ = include_external;
    if let Some(p) = explicit_path {
        return vec![p.to_path_buf()];
    }

    let mut candidates = Vec::new();

    #[cfg(unix)]
    if let Ok(home) = std::env::var("HOME") {
        let h = PathBuf::from(home);
        candidates.push(h.join(".local/share/Steam"));
        candidates.push(h.join(".steam/steam"));
        candidates.push(h.join(".steam/debian-installation"));
        candidates.push(h.join(".var/app/com.valvesoftware.Steam/.local/share/Steam"));
        candidates.push(h.join("Library/Application Support/Steam"));
    }

    // Optional Steam Deck / removable media scan (disabled by default to avoid touching backups)
    #[cfg(target_os = "linux")]
    if include_external {
        for base in ["/run/media/mmcblk0p1", "/run/media/deck"] {
            let p = PathBuf::from(base);
            if p.join("steamapps").is_dir() {
                candidates.push(p.clone());
            }
            if p.join("SteamLibrary/steamapps").is_dir() {
                candidates.push(p.join("SteamLibrary"));
            }
            if let Ok(rd) = fs::read_dir(&p) {
                for entry in rd.flatten() {
                    let sub = entry.path();
                    if sub.join("steamapps").is_dir() {
                        candidates.push(sub.clone());
                    }
                    if sub.join("SteamLibrary/steamapps").is_dir() {
                        candidates.push(sub.join("SteamLibrary"));
                    }
                }
            }
        }
    }

    #[cfg(windows)]
    {
        if let Ok(pf86) = std::env::var("ProgramFiles(x86)") {
            candidates.push(PathBuf::from(pf86).join("Steam"));
        }
        if let Ok(pf) = std::env::var("ProgramFiles") {
            candidates.push(PathBuf::from(pf).join("Steam"));
        }
    }

    dedup_existing_dirs(candidates)
}

fn dedup_existing_dirs(paths: Vec<PathBuf>) -> Vec<PathBuf> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for p in paths {
        if !p.is_dir() {
            continue;
        }
        let key = fs::canonicalize(&p).unwrap_or_else(|_| p.clone());
        if seen.insert(key) {
            out.push(p);
        }
    }
    out
}

/// Expand Steam roots into all configured Steam library directories (`steamapps` parents).
pub fn collect_libraries(roots: &[PathBuf]) -> Vec<PathBuf> {
    let mut all = Vec::new();
    for root in roots {
        all.push(root.clone());
        let vdf_path = root.join("steamapps/libraryfolders.vdf");
        if let Ok(text) = fs::read_to_string(&vdf_path) {
            all.extend(parse_library_folders(&text));
        }
        let config_vdf = root.join("config/libraryfolders.vdf");
        if let Ok(text) = fs::read_to_string(&config_vdf) {
            all.extend(parse_library_folders(&text));
        }
    }
    dedup_existing_dirs(all)
}

/// Collect installed `(appid -> name)` across all discovered `steamapps/appmanifest_*.acf`.
/// Fail-closed: if `steamapps` cannot be read, that library is excluded from scanning;
/// if an `appmanifest_<id>.acf` file fails to read or isn't valid UTF-8, `<id>` from the
/// filename is still recorded as installed so I/O errors never mark active games as orphans.
pub fn collect_installed_apps(libraries: &[PathBuf]) -> (HashMap<u64, String>, Vec<PathBuf>) {
    let mut apps = HashMap::new();
    let mut readable_libs = Vec::new();

    for lib in libraries {
        let steamapps = lib.join("steamapps");
        if !steamapps.is_dir() {
            continue;
        }
        let Ok(rd) = fs::read_dir(&steamapps) else {
            eprintln!(
                "steam-diet: warning: skipping unreadable library {}",
                steamapps.display()
            );
            continue;
        };
        readable_libs.push(lib.clone());

        for entry in rd {
            let Ok(entry) = entry else {
                continue;
            };
            let path = entry.path();
            let Some(fname) = path.file_name().and_then(|s| s.to_str()) else {
                continue;
            };
            if let Some(rest) = fname
                .strip_prefix("appmanifest_")
                .and_then(|s| s.strip_suffix(".acf"))
            {
                let fallback_id = rest.parse::<u64>().ok();
                match fs::read(&path) {
                    Ok(bytes) => {
                        let text = String::from_utf8_lossy(&bytes);
                        if let Some((appid, name)) = parse_app_manifest(&text) {
                            apps.insert(appid, name);
                        } else if let Some(id) = fallback_id {
                            apps.entry(id)
                                .or_insert_with(|| "Installed (unparsed manifest)".to_string());
                        }
                    }
                    Err(_) => {
                        if let Some(id) = fallback_id {
                            apps.entry(id)
                                .or_insert_with(|| "Installed (unreadable manifest)".to_string());
                        }
                    }
                }
            }
        }
    }
    (apps, readable_libs)
}

/// Iteratively compute directory size using `symlink_metadata` so Proton symlinks
/// (such as `dosdevices/z: -> /`) are NEVER traversed and deep directories cannot overflow the stack.
pub fn dir_size_no_follow(root: &Path) -> u64 {
    let mut total = 0_u64;
    let mut stack = vec![root.to_path_buf()];

    while let Some(path) = stack.pop() {
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if meta.file_type().is_symlink() {
            continue;
        }
        if meta.is_file() {
            total = total.saturating_add(meta.len());
            continue;
        }
        if !meta.is_dir() {
            continue;
        }
        let Ok(rd) = fs::read_dir(&path) else {
            continue;
        };
        for entry in rd.flatten() {
            stack.push(entry.path());
        }
    }
    total
}

/// Scan all readable libraries for `compatdata` and `shadercache` directories.
pub fn scan_libraries(libraries: &[PathBuf]) -> Vec<CacheEntry> {
    let (installed, readable_libs) = collect_installed_apps(libraries);
    let mut results = Vec::new();

    for lib in readable_libs {
        let steamapps = lib.join("steamapps");
        for (subdir, kind) in [
            ("compatdata", EntryKind::CompatData),
            ("shadercache", EntryKind::ShaderCache),
        ] {
            let base = steamapps.join(subdir);
            let Ok(rd) = fs::read_dir(&base) else {
                continue;
            };
            for entry in rd.flatten() {
                let p = entry.path();
                let Ok(meta) = fs::symlink_metadata(&p) else {
                    continue;
                };
                if meta.file_type().is_symlink() || !meta.is_dir() {
                    continue;
                }
                let Some(fname) = p.file_name().and_then(|s| s.to_str()) else {
                    continue;
                };
                let Ok(appid) = fname.parse::<u64>() else {
                    continue;
                };
                if appid == 0 {
                    continue;
                }

                let protected = is_protected_runtime(appid);
                let non_steam = is_non_steam_shortcut(appid);
                let installed_name = installed.get(&appid).cloned();
                let orphaned = installed_name.is_none() && !protected && !non_steam;
                let name = installed_name.unwrap_or_else(|| {
                    if protected {
                        "Steam Runtime / Proton".to_string()
                    } else if non_steam {
                        "Non-Steam Shortcut (protected)".to_string()
                    } else {
                        "Orphaned (not installed)".to_string()
                    }
                });
                let bytes = dir_size_no_follow(&p);

                results.push(CacheEntry {
                    appid,
                    name,
                    kind,
                    path: p,
                    bytes,
                    orphaned,
                    protected_runtime: protected,
                    non_steam,
                });
            }
        }
    }

    results.sort_by_key(|a| std::cmp::Reverse(a.bytes));
    results
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir(tag: &str) -> PathBuf {
        let ns = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("steam_diet_{tag}_{ns}"));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn detects_installed_vs_orphaned_and_protected() {
        let root = temp_dir("scan");
        let steamapps = root.join("steamapps");
        fs::create_dir_all(steamapps.join("compatdata/730")).unwrap();
        fs::create_dir_all(steamapps.join("compatdata/999999")).unwrap();
        fs::create_dir_all(steamapps.join("compatdata/228980")).unwrap();
        fs::create_dir_all(steamapps.join("shadercache/999999")).unwrap();

        fs::write(
            steamapps.join("appmanifest_730.acf"),
            "\"AppState\" { \"appid\" \"730\" \"name\" \"Counter-Strike 2\" }",
        )
        .unwrap();
        fs::write(steamapps.join("compatdata/730/pfx.bin"), vec![1_u8; 1024]).unwrap();
        fs::write(
            steamapps.join("compatdata/999999/old.bin"),
            vec![2_u8; 4096],
        )
        .unwrap();
        fs::write(
            steamapps.join("shadercache/999999/dxvk.bin"),
            vec![3_u8; 2048],
        )
        .unwrap();

        let entries = scan_libraries(std::slice::from_ref(&root));
        assert_eq!(entries.len(), 4);

        let orphan_bytes: u64 = entries.iter().filter(|e| e.orphaned).map(|e| e.bytes).sum();
        assert_eq!(orphan_bytes, 4096 + 2048);

        let cs2 = entries.iter().find(|e| e.appid == 730).unwrap();
        assert!(!cs2.orphaned);
        assert_eq!(cs2.name, "Counter-Strike 2");
        assert_eq!(cs2.bytes, 1024);

        let redist = entries.iter().find(|e| e.appid == 228980).unwrap();
        assert!(!redist.orphaned);
        assert!(redist.protected_runtime);

        // Non-Steam shortcut AppID (>= 0x8000_0000) must never be flagged as orphan
        let non_steam_dir = steamapps.join("compatdata/3096252364");
        fs::create_dir_all(&non_steam_dir).unwrap();

        // Corrupt / non-UTF-8 manifest must still protect the appid from orphan deletion
        fs::write(steamapps.join("appmanifest_555555.acf"), [0xFF, 0xFE, 0x00]).unwrap();
        fs::create_dir_all(steamapps.join("compatdata/555555")).unwrap();

        let entries2 = scan_libraries(std::slice::from_ref(&root));
        let shortcut = entries2.iter().find(|e| e.appid == 3096252364).unwrap();
        assert!(!shortcut.orphaned);
        assert!(shortcut.non_steam);

        let corrupt_app = entries2.iter().find(|e| e.appid == 555555).unwrap();
        assert!(!corrupt_app.orphaned);

        let _ = fs::remove_dir_all(root);
    }
}
