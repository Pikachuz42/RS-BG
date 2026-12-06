use std::path::{Path, PathBuf};
use std::process::Command;

use crate::library::{Game, GameSource};

pub fn discover_games() -> Vec<Game> {
    let Some(program_data) = std::env::var_os("ProgramData") else {
        return Vec::new();
    };
    let metadata_root = PathBuf::from(program_data)
        .join("Riot Games")
        .join("Metadata");
    let Ok(entries) = std::fs::read_dir(&metadata_root) else {
        return Vec::new();
    };

    let mut games = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let Some(directory_name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        let Some(product) = directory_name.strip_suffix(".live") else {
            continue;
        };
        let Some((name, process)) = known_product(product) else {
            continue;
        };
        let Some(settings_path) = find_settings(&path) else {
            continue;
        };
        let Ok(settings) = std::fs::read_to_string(settings_path) else {
            continue;
        };
        let Some(install_dir) = field(&settings, "product_install_full_path").map(PathBuf::from)
        else {
            continue;
        };
        if !install_dir.exists() {
            continue;
        }
        let icon = find_icon(&path, product);
        games.push(Game {
            id: format!("riot:{product}"),
            name: name.to_string(),
            source: GameSource::Riot {
                product: product.to_string(),
            },
            process: process.to_string(),
            install_dir,
            exe_path: None,
            size_on_disk: 0,
            icon,
        });
    }

    games.sort_by_key(|game| game.name.to_lowercase());
    games
}

pub fn launch(product: &str) -> Result<(), String> {
    let client = riot_client_path().ok_or_else(|| {
        "Riot Client was not found. Start Riot Client once, then try again.".to_string()
    })?;
    Command::new(client)
        .args(launch_args(product))
        .spawn()
        .map(|_| ())
        .map_err(|error| format!("Could not start Riot Client: {error}"))
}

pub fn launch_args(product: &str) -> [String; 2] {
    [
        format!("--launch-product={product}"),
        "--launch-patchline=live".to_string(),
    ]
}

fn known_product(product: &str) -> Option<(&'static str, &'static str)> {
    match product {
        "valorant" => Some(("VALORANT", "VALORANT-Win64-Shipping.exe")),
        "league_of_legends" => Some(("League of Legends", "League of Legends.exe")),
        "teamfighttactics" => Some(("Teamfight Tactics", "TFTClient-Win64-Shipping.exe")),
        _ => None,
    }
}

fn find_settings(dir: &Path) -> Option<PathBuf> {
    let entries = std::fs::read_dir(dir).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.ends_with(".product_settings.yaml"))
        {
            return Some(path);
        }
    }
    None
}

fn find_icon(dir: &Path, product: &str) -> Option<PathBuf> {
    let preferred = dir.join(format!("{product}.live.ico"));
    if preferred.exists() {
        return Some(preferred);
    }
    let entries = std::fs::read_dir(dir).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("ico"))
        {
            return Some(path);
        }
    }
    None
}

fn field(text: &str, key: &str) -> Option<String> {
    for line in text.lines() {
        let line = line.trim();
        let Some(rest) = line.strip_prefix(key) else {
            continue;
        };
        let Some(rest) = rest.trim_start().strip_prefix(':') else {
            continue;
        };
        let value = rest.trim().trim_matches('"');
        if !value.is_empty() {
            return Some(value.to_string());
        }
    }
    None
}

fn riot_client_path() -> Option<PathBuf> {
    if let Some(program_data) = std::env::var_os("ProgramData") {
        let installs = PathBuf::from(program_data)
            .join("Riot Games")
            .join("RiotClientInstalls.json");
        if let Ok(text) = std::fs::read_to_string(installs) {
            for line in text.lines() {
                let line = line.trim();
                if !line.starts_with("\"rc_live\"") {
                    continue;
                }
                if let Some(path) = quoted_value(line) {
                    let path = PathBuf::from(path);
                    if path.exists() {
                        return Some(path);
                    }
                }
            }
        }
    }

    let fallback = PathBuf::from(r"C:\Riot Games\Riot Client\RiotClientServices.exe");
    fallback.exists().then_some(fallback)
}

fn quoted_value(line: &str) -> Option<String> {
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
    values.get(1).cloned()
}

#[cfg(test)]
mod tests {
    use super::{field, known_product, launch_args};

    #[test]
    fn parses_install_path() {
        let text = r#"
            product_install_full_path: "C:/Riot Games/VALORANT/live"
            product_install_root: "C:/Riot Games"
        "#;
        assert_eq!(
            field(text, "product_install_full_path").as_deref(),
            Some("C:/Riot Games/VALORANT/live")
        );
    }

    #[test]
    fn builds_riot_launch_args() {
        assert_eq!(
            launch_args("valorant"),
            [
                "--launch-product=valorant".to_string(),
                "--launch-patchline=live".to_string()
            ]
        );
    }

    #[test]
    fn maps_known_riot_games() {
        assert_eq!(
            known_product("valorant"),
            Some(("VALORANT", "VALORANT-Win64-Shipping.exe"))
        );
        assert_eq!(
            known_product("league_of_legends"),
            Some(("League of Legends", "League of Legends.exe"))
        );
        assert!(known_product("unknown").is_none());
    }

    #[test]
    #[ignore = "requires a local Riot installation"]
    fn discovers_local_riot() {
        let games = super::discover_games();
        assert!(!games.is_empty(), "no Riot games found");
        for game in games {
            eprintln!(
                "{} ({}) at {}",
                game.name,
                game.id,
                game.install_dir.display()
            );
        }
    }
}
