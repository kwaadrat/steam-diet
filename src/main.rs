mod scanner;
mod vdf;

use scanner::{collect_libraries, discover_steam_roots, scan_libraries, CacheEntry};
use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;

fn human_bytes(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    let b = bytes as f64;
    if b >= GB {
        format!("{:.2} GB", b / GB)
    } else if b >= MB {
        format!("{:.1} MB", b / MB)
    } else if b >= KB {
        format!("{:.1} KB", b / KB)
    } else {
        format!("{bytes} B")
    }
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

fn print_help() {
    eprintln!(
        "steam-diet {}\n\
         Zero-dependency Steam & Steam Deck compatdata/shadercache analyzer and orphan cleaner\n\n\
         USAGE:\n\
         \tsteam-diet [--orphans] [--json] [--scan-media] [--path <dir>]\n\
         \tsteam-diet --clean [--dry-run] [--yes] [--appids <id1,id2,...>] [--path <dir>]\n\n\
         FLAGS:\n\
         \t--orphans          Show only orphaned entries (not in any appmanifest_*.acf)\n\
         \t--clean            Delete orphaned compatdata & shadercache directories\n\
         \t--dry-run          Show what --clean would delete without deleting anything\n\
         \t-y, --yes          Skip interactive confirmation when --clean is set\n\
         \t--appids <ids>     Restrict --clean to comma-separated AppIDs\n\
         \t--scan-media       Also scan /run/media/* outside libraryfolders.vdf\n\
         \t--json             Emit JSON report on stdout\n\
         \t--path <dir>       Explicit Steam root directory\n\
         \t-h, --help         Print help\n\
         \t-V, --version      Print version",
        env!("CARGO_PKG_VERSION")
    );
}

fn print_line(line: &str) -> bool {
    match writeln!(io::stdout(), "{line}") {
        Ok(()) => true,
        Err(e) if e.kind() == io::ErrorKind::BrokenPipe => false,
        Err(e) => {
            eprintln!("steam-diet: stdout error: {e}");
            false
        }
    }
}

fn print_table(entries: &[CacheEntry], orphans_only: bool) {
    let filtered: Vec<&CacheEntry> = entries
        .iter()
        .filter(|e| !orphans_only || e.orphaned)
        .collect();

    if filtered.is_empty() {
        let _ = print_line("No matching compatdata or shadercache entries found.");
        return;
    }

    if !print_line(&format!(
        "{:<10} {:<12} {:<10} {:>10}  NAME",
        "APPID", "TYPE", "STATUS", "SIZE"
    )) {
        return;
    }
    if !print_line(&"-".repeat(72)) {
        return;
    }

    for e in &filtered {
        let status = if e.orphaned {
            "ORPHAN"
        } else if e.protected_runtime {
            "RUNTIME"
        } else if e.non_steam {
            "NON-STEAM"
        } else {
            "ACTIVE"
        };
        if !print_line(&format!(
            "{:<10} {:<12} {:<10} {:>10}  {}",
            e.appid,
            e.kind.as_str(),
            status,
            human_bytes(e.bytes),
            e.name
        )) {
            return;
        }
    }

    let total: u64 = entries.iter().map(|e| e.bytes).sum();
    let reclaimable: u64 = entries.iter().filter(|e| e.orphaned).map(|e| e.bytes).sum();
    let orphan_count = entries.iter().filter(|e| e.orphaned).count();

    if !print_line(&"-".repeat(72)) {
        return;
    }
    let _ = print_line(&format!(
        "Total scanned: {} ({} entries) | Reclaimable orphans: {} ({} dirs)",
        human_bytes(total),
        entries.len(),
        human_bytes(reclaimable),
        orphan_count
    ));
}

fn print_json(entries: &[CacheEntry], orphans_only: bool) {
    let filtered: Vec<&CacheEntry> = entries
        .iter()
        .filter(|e| !orphans_only || e.orphaned)
        .collect();
    let total_bytes: u64 = entries.iter().map(|e| e.bytes).sum();
    let reclaimable: u64 = entries.iter().filter(|e| e.orphaned).map(|e| e.bytes).sum();
    let protected_bytes: u64 = entries
        .iter()
        .filter(|e| !e.orphaned && (e.protected_runtime || e.non_steam))
        .map(|e| e.bytes)
        .sum();
    let active_bytes: u64 = total_bytes
        .saturating_sub(reclaimable)
        .saturating_sub(protected_bytes);
    let orphan_count = entries.iter().filter(|e| e.orphaned).count();

    println!("{{");
    println!("  \"total_bytes\": {total_bytes},");
    println!("  \"active_bytes\": {active_bytes},");
    println!("  \"protected_bytes\": {protected_bytes},");
    println!("  \"total_entries\": {},", entries.len());
    println!("  \"orphan_count\": {orphan_count},");
    println!("  \"reclaimable_bytes\": {reclaimable},");
    println!("  \"entries\": [");
    for (i, e) in filtered.iter().enumerate() {
        let comma = if i + 1 < filtered.len() { "," } else { "" };
        println!(
            "    {{\"appid\": {}, \"kind\": \"{}\", \"orphaned\": {}, \"protected\": {}, \"bytes\": {}, \"name\": \"{}\", \"path\": \"{}\"}}{comma}",
            e.appid,
            e.kind.as_str(),
            e.orphaned,
            e.protected_runtime || e.non_steam,
            e.bytes,
            json_escape(&e.name),
            json_escape(&e.path.to_string_lossy())
        );
    }
    println!("  ]");
    println!("}}");
}

fn confirm_clean(orphan_count: usize, reclaimable: u64) -> bool {
    print!(
        "Delete {orphan_count} orphaned directories ({})? [y/N]: ",
        human_bytes(reclaimable)
    );
    let _ = io::stdout().flush();
    let mut line = String::new();
    if io::stdin().read_line(&mut line).is_err() {
        return false;
    }
    matches!(line.trim().to_ascii_lowercase().as_str(), "y" | "yes")
}

fn main() {
    let mut orphans_only = false;
    let mut clean = false;
    let mut dry_run = false;
    let mut yes = false;
    let mut json = false;
    let mut scan_media = false;
    let mut appid_filter: Option<std::collections::HashSet<u64>> = None;
    let mut explicit_path: Option<PathBuf> = None;

    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => {
                print_help();
                return;
            }
            "-V" | "--version" => {
                println!("steam-diet {}", env!("CARGO_PKG_VERSION"));
                return;
            }
            "--orphans" => orphans_only = true,
            "--clean" => clean = true,
            "--dry-run" => dry_run = true,
            "-y" | "--yes" => yes = true,
            "--json" => json = true,
            "--scan-media" => scan_media = true,
            "--appids" => {
                let Some(val) = args.next() else {
                    eprintln!("steam-diet: --appids requires a comma-separated list");
                    std::process::exit(2);
                };
                let mut set = std::collections::HashSet::new();
                for part in val.split(',').filter(|s| !s.is_empty()) {
                    match part.trim().parse::<u64>() {
                        Ok(id) => {
                            set.insert(id);
                        }
                        Err(_) => {
                            eprintln!("steam-diet: invalid appid '{part}'");
                            std::process::exit(2);
                        }
                    }
                }
                appid_filter = Some(set);
            }
            "--path" => {
                let Some(val) = args.next() else {
                    eprintln!("steam-diet: --path requires a directory");
                    std::process::exit(2);
                };
                explicit_path = Some(PathBuf::from(val));
            }
            other => {
                eprintln!("steam-diet: unknown argument '{other}' (see --help)");
                std::process::exit(2);
            }
        }
    }

    let roots = discover_steam_roots(explicit_path.as_deref(), scan_media);
    if roots.is_empty() {
        eprintln!("steam-diet: no Steam root directory found (use --path <dir>)");
        std::process::exit(1);
    }

    let libraries = collect_libraries(&roots);
    let entries = scan_libraries(&libraries);

    if json {
        print_json(&entries, orphans_only);
        return;
    }

    if !clean {
        print_table(&entries, orphans_only);
        return;
    }

    let orphans: Vec<&CacheEntry> = entries
        .iter()
        .filter(|e| {
            e.orphaned
                && appid_filter
                    .as_ref()
                    .is_none_or(|allowed| allowed.contains(&e.appid))
        })
        .collect();
    if orphans.is_empty() {
        println!("Nothing to clean — 0 orphaned compatdata/shadercache directories.");
        return;
    }

    let reclaimable: u64 = orphans.iter().map(|e| e.bytes).sum();
    if dry_run {
        println!(
            "[DRY RUN] Would delete {} orphaned directories:",
            orphans.len()
        );
        for e in &orphans {
            println!("  {}  ({})", e.path.display(), human_bytes(e.bytes));
        }
        println!("[DRY RUN] Total reclaimable: {}", human_bytes(reclaimable));
        return;
    }

    if !yes && !confirm_clean(orphans.len(), reclaimable) {
        println!("Aborted.");
        return;
    }

    let mut freed = 0_u64;
    let mut removed = 0_usize;
    for e in orphans {
        match fs::remove_dir_all(&e.path) {
            Ok(()) => {
                freed = freed.saturating_add(e.bytes);
                removed += 1;
            }
            Err(err) => {
                eprintln!("failed to remove {}: {err}", e.path.display());
            }
        }
    }
    println!(
        "Cleaned {removed} directories, freed {}.",
        human_bytes(freed)
    );
}
