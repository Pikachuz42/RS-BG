use std::mem::size_of;
use std::path::{Path, PathBuf};

use windows_sys::Win32::System::Registry::{
    RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_CURRENT_USER, KEY_READ, REG_SZ,
};
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

use crate::library::{find_steam_cover, Game, GameSource};

pub fn discover_games() -> Result<Vec<Game>, String> {
    let root = steam_root().ok_or_else(|| "Steam installation not found.".to_string())?;
    let libraries = libraries(&root);
    let mut games = Vec::new();

    for library in libraries {
        let steamapps = library.join("steamapps");
        let Ok(entries) = std::fs::read_dir(&steamapps) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Some(file_name) = path.file_name().and_then(|name| name.to_str()) else {
                continue;
            };
            if !file_name.starts_with("appmanifest_") || !file_name.ends_with(".acf") {
                continue;
            }
            let Some(appid) = file_name
                .strip_prefix("appmanifest_")
                .and_then(|name| name.strip_suffix(".acf"))
                .and_then(|name| name.parse::<u32>().ok())
            else {
                continue;
            };
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue;
            };
            if appid == 228_980 {
                continue;
            }
            if let Some(game) = parse_manifest(appid, &library, &text, &root) {
                if game.install_dir.exists() {
                    games.push(game);
                }
            }
        }
    }

    games.sort_by(|left, right| {
        left.appid()
            .cmp(&right.appid())
            .then_with(|| left.name.to_lowercase().cmp(&right.name.to_lowercase()))
    });
    games.dedup_by_key(|game| game.appid());
    games.sort_by_key(|game| game.name.to_lowercase());
    Ok(games)
}

pub fn launch(appid: u32) -> Result<(), String> {
    let operation = wide("open");
    let url = wide(&format!("steam://rungameid/{appid}"));
    let result = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            operation.as_ptr(),
            url.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    };
    if result as isize > 32 {
        Ok(())
    } else {
        Err(format!(
            "Steam could not launch app {appid} (ShellExecute returned {}).",
            result as isize
        ))
    }
}

pub fn steam_root() -> Option<PathBuf> {
    if let Some(path) = registry_string(HKEY_CURRENT_USER, r"Software\Valve\Steam", "SteamPath") {
        let path = PathBuf::from(path.replace('/', "\\"));
        if path.exists() {
            return Some(path);
        }
    }

    let mut candidates = Vec::new();
    if let Some(program_files) = std::env::var_os("ProgramFiles(x86)") {
        candidates.push(PathBuf::from(program_files).join("Steam"));
    }
    if let Some(program_files) = std::env::var_os("ProgramFiles") {
        candidates.push(PathBuf::from(program_files).join("Steam"));
    }
    candidates.into_iter().find(|path| path.exists())
}

fn libraries(root: &Path) -> Vec<PathBuf> {
    let mut libraries = vec![root.to_path_buf()];
    let vdf = root.join("steamapps").join("libraryfolders.vdf");
    if let Ok(text) = std::fs::read_to_string(vdf) {
        for (key, value) in quoted_pairs(&text) {
            if key != "path" && key.parse::<u32>().is_err() {
                continue;
            }
            let path = PathBuf::from(value.replace('/', "\\"));
            if path.exists() && !libraries.iter().any(|item| same_path(item, &path)) {
                libraries.push(path);
            }
        }
    }
    libraries
}

fn parse_manifest(appid: u32, library: &Path, text: &str, root: &Path) -> Option<Game> {
    let pairs = quoted_pairs(text);
    let name = value(&pairs, "name")?;
    let install_dir_name = value(&pairs, "installdir")?;
    let install_dir = library
        .join("steamapps")
        .join("common")
        .join(install_dir_name);
    let size_on_disk = value(&pairs, "SizeOnDisk")
        .and_then(|value| value.parse::<u64>().ok())
        .unwrap_or(0);

    Some(Game {
        id: format!("steam:{appid}"),
        name,
        source: GameSource::Steam { appid },
        process: String::new(),
        install_dir,
        exe_path: None,
        size_on_disk,
        icon: find_steam_cover(root, appid),
    })
}

fn value(pairs: &[(String, String)], key: &str) -> Option<String> {
    pairs
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case(key))
        .map(|(_, value)| value.clone())
}

fn quoted_pairs(text: &str) -> Vec<(String, String)> {
    let mut pairs = Vec::new();
    for line in text.lines() {
        let mut values = Vec::new();
        let mut chars = line.chars().peekable();
        while let Some(ch) = chars.next() {
            if ch != '"' {
                continue;
            }
            let mut value = String::new();
            while let Some(ch) = chars.next() {
                match ch {
                    '"' => break,
                    '\\' => {
                        if let Some(next) = chars.next() {
                            value.push(next);
                        }
                    }
                    _ => value.push(ch),
                }
            }
            values.push(value);
        }
        if values.len() >= 2 {
            pairs.push((values[0].clone(), values[1].clone()));
        }
    }
    pairs
}

fn registry_string(root: HKEY, subkey: &str, name: &str) -> Option<String> {
    let subkey = wide(subkey);
    let name = wide(name);
    unsafe {
        let mut key: HKEY = std::ptr::null_mut();
        if RegOpenKeyExW(root, subkey.as_ptr(), 0, KEY_READ, &mut key) != 0 {
            return None;
        }

        let mut kind = 0u32;
        let mut size = 0u32;
        if RegQueryValueExW(
            key,
            name.as_ptr(),
            std::ptr::null(),
            &mut kind,
            std::ptr::null_mut(),
            &mut size,
        ) != 0
            || kind != REG_SZ
            || size == 0
        {
            RegCloseKey(key);
            return None;
        }

        let mut buffer = vec![0u8; size as usize];
        let result = RegQueryValueExW(
            key,
            name.as_ptr(),
            std::ptr::null(),
            &mut kind,
            buffer.as_mut_ptr(),
            &mut size,
        );
        RegCloseKey(key);
        if result != 0 {
            return None;
        }

        let units = std::slice::from_raw_parts(
            buffer.as_ptr().cast::<u16>(),
            buffer.len() / size_of::<u16>(),
        );
        let text = String::from_utf16_lossy(units);
        Some(text.trim_end_matches('\0').to_string())
    }
}

fn same_path(left: &Path, right: &Path) -> bool {
    left.to_string_lossy()
        .eq_ignore_ascii_case(&right.to_string_lossy())
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(test)]
mod tests {
    use super::{parse_manifest, quoted_pairs};
    use std::path::Path;

    #[test]
    fn parses_vdf_pairs() {
        let text = r#"
            "libraryfolders"
            {
                "0"
                {
                    "path" "C:\\Program Files (x86)\\Steam"
                }
                "1"
                {
                    "path" "D:\\SteamLibrary"
                }
            }
        "#;
        let pairs = quoted_pairs(text);
        let paths: Vec<_> = pairs
            .iter()
            .filter(|(key, _)| key == "path")
            .map(|(_, value)| value.as_str())
            .collect();
        assert_eq!(
            paths,
            vec![r"C:\Program Files (x86)\Steam", r"D:\SteamLibrary"]
        );
    }

    #[test]
    #[ignore = "requires a local Steam installation"]
    fn discovers_local_steam() {
        let games = super::discover_games().expect("Steam library should be readable");
        assert!(!games.is_empty(), "no installed Steam games found");
        for game in games {
            eprintln!(
                "{} ({}) at {}",
                game.name,
                game.appid().unwrap_or(0),
                game.install_dir.display()
            );
        }
    }

    #[test]
    fn parses_manifest() {
        let text = r#"
            "AppState"
            {
                "appid" "123"
                "name" "Example Game"
                "installdir" "ExampleGame"
                "SizeOnDisk" "123456"
                "LastPlayed" "1700000000"
            }
        "#;
        let game = parse_manifest(123, Path::new(r"D:\SteamLibrary"), text, Path::new("."))
            .expect("manifest should parse");
        assert_eq!(game.name, "Example Game");
        assert_eq!(
            game.install_dir,
            Path::new(r"D:\SteamLibrary\steamapps\common\ExampleGame")
        );
        assert_eq!(game.size_on_disk, 123456);
        assert_eq!(game.appid(), Some(123));
    }
}
