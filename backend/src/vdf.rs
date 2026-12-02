use std::collections::HashMap;
use std::path::PathBuf;

/// Tokenize quoted strings in Valve KeyValues (VDF / ACF) format.
fn parse_kv_pairs(input: &str) -> Vec<(String, String)> {
    let mut pairs = Vec::new();
    let mut tokens = Vec::new();
    let mut chars = input.chars().peekable();

    while let Some(c) = chars.next() {
        match c {
            '/' if chars.peek() == Some(&'/') => {
                for ch in chars.by_ref() {
                    if ch == '\n' {
                        break;
                    }
                }
            }
            '"' => {
                let mut s = String::new();
                while let Some(ch) = chars.next() {
                    if ch == '\\' {
                        if let Some(esc) = chars.next() {
                            match esc {
                                'n' => s.push('\n'),
                                't' => s.push('\t'),
                                other => s.push(other),
                            }
                        }
                    } else if ch == '"' {
                        break;
                    } else {
                        s.push(ch);
                    }
                }
                tokens.push(s);
            }
            '{' | '}' => {
                tokens.push(c.to_string());
            }
            _ => {}
        }
    }

    let mut i = 0;
    while i + 1 < tokens.len() {
        let k = &tokens[i];
        let v = &tokens[i + 1];
        if k != "{" && k != "}" && v != "{" && v != "}" {
            pairs.push((k.clone(), v.clone()));
            i += 2;
        } else {
            i += 1;
        }
    }

    pairs
}

/// Extract Steam library root paths from `libraryfolders.vdf`.
pub fn parse_library_folders(content: &str) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    for (k, v) in parse_kv_pairs(content) {
        if k.eq_ignore_ascii_case("path") && !v.is_empty() {
            paths.push(PathBuf::from(v));
        }
    }
    paths
}

/// Extract `(appid, name)` from an `appmanifest_<id>.acf` file.
pub fn parse_app_manifest(content: &str) -> Option<(u64, String)> {
    let mut appid: Option<u64> = None;
    let mut name: Option<String> = None;

    for (k, v) in parse_kv_pairs(content) {
        if k.eq_ignore_ascii_case("appid") && appid.is_none() {
            appid = v.parse::<u64>().ok();
        } else if k.eq_ignore_ascii_case("name") && name.is_none() {
            name = Some(v);
        }
        if appid.is_some() && name.is_some() {
            break;
        }
    }

    Some((appid?, name.unwrap_or_else(|| "Unknown".to_string())))
}

/// Parse Valve's `appinfo`/static map keys if needed for arbitrary lookups.
#[allow(dead_code)]
pub fn parse_kv_map(content: &str) -> HashMap<String, String> {
    parse_kv_pairs(content).into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_modern_library_folders_vdf() {
        let vdf = r#"
"libraryfolders"
{
    "0"
    {
        "path"        "/home/deck/.local/share/Steam"
        "label"       ""
        "apps"
        {
            "730"     "38492019200"
        }
    }
    "1"
    {
        "path"        "/run/media/mmcblk0p1/SteamLibrary"
        "label"       "SDCard"
    }
}
"#;
        let libs = parse_library_folders(vdf);
        assert_eq!(libs.len(), 2);
        assert_eq!(libs[0], PathBuf::from("/home/deck/.local/share/Steam"));
        assert_eq!(libs[1], PathBuf::from("/run/media/mmcblk0p1/SteamLibrary"));
    }

    #[test]
    fn parses_appmanifest_acf() {
        let acf = r#"
"AppState"
{
    "appid"     "730"
    "Universe"  "1"
    "name"      "Counter-Strike 2"
    "StateFlags" "4"
}
"#;
        let parsed = parse_app_manifest(acf).expect("valid acf");
        assert_eq!(parsed, (730, "Counter-Strike 2".to_string()));
    }

    #[test]
    fn handles_windows_escaped_paths() {
        let vdf = r#"
"libraryfolders"
{
    "0"
    {
        "path" "C:\\Program Files (x86)\\Steam"
    }
}
"#;
        let libs = parse_library_folders(vdf);
        assert_eq!(libs, vec![PathBuf::from(r"C:\Program Files (x86)\Steam")]);
    }
}
