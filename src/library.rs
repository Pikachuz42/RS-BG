use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GameSource {
    Steam {
        appid: u32,
    },
    Riot {
        product: String,
    },
    Manual {
        executable: String,
        args: Vec<String>,
    },
}

#[derive(Clone, Debug)]
pub struct Game {
    pub id: String,
    pub name: String,
    pub source: GameSource,
    pub process: String,
    pub install_dir: PathBuf,
    pub exe_path: Option<String>,
    pub size_on_disk: u64,
    pub icon: Option<PathBuf>,
}

impl Game {
    pub fn appid(&self) -> Option<u32> {
        match self.source {
            GameSource::Steam { appid } => Some(appid),
            GameSource::Riot { .. } | GameSource::Manual { .. } => None,
        }
    }

    pub fn source_label(&self) -> &'static str {
        match self.source {
            GameSource::Steam { .. } => "Steam",
            GameSource::Riot { .. } => "Riot",
            GameSource::Manual { .. } => "Manual",
        }
    }

    pub fn meta_label(&self) -> String {
        match &self.source {
            GameSource::Steam { appid } => format!("App {appid}"),
            GameSource::Riot { product } => product.replace('_', " "),
            GameSource::Manual { executable, .. } => Path::new(executable)
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_else(|| "Custom".into()),
        }
    }

    pub fn manual(entry: &crate::config::ManualGame) -> Option<Self> {
        if entry.executable.trim().is_empty() {
            return None;
        }
        let executable = entry.executable.clone();
        let path = PathBuf::from(&executable);
        let process = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        let install_dir = if entry.install_dir.is_empty() {
            path.parent()
                .unwrap_or_else(|| Path::new("."))
                .to_path_buf()
        } else {
            PathBuf::from(&entry.install_dir)
        };
        let icon = if entry.icon.is_empty() {
            None
        } else {
            Some(PathBuf::from(&entry.icon))
        };
        Some(Self {
            id: entry.id(),
            name: entry.name.clone(),
            source: GameSource::Manual {
                executable,
                args: entry.args.split_whitespace().map(str::to_string).collect(),
            },
            process,
            install_dir,
            exe_path: Some(path.to_string_lossy().into_owned()),
            size_on_disk: 0,
            icon,
        })
    }
}

pub fn find_steam_cover(root: &Path, appid: u32) -> Option<PathBuf> {
    let base = root
        .join("appcache")
        .join("librarycache")
        .join(appid.to_string());
    let mut files = Vec::new();
    collect_files(&base, &mut files, 3);
    files
        .iter()
        .find(|path| {
            path.file_name()
                .is_some_and(|name| name.eq_ignore_ascii_case("library_600x900.jpg"))
        })
        .or_else(|| {
            files.iter().find(|path| {
                path.file_name()
                    .is_some_and(|name| name.eq_ignore_ascii_case("library_header.jpg"))
            })
        })
        .cloned()
}

fn collect_files(dir: &Path, files: &mut Vec<PathBuf>, depth: usize) {
    if depth == 0 {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_files(&path, files, depth - 1);
        } else if let Some(extension) = path.extension() {
            if extension.eq_ignore_ascii_case("jpg") || extension.eq_ignore_ascii_case("png") {
                files.push(path);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::find_steam_cover;
    use std::path::Path;

    #[test]
    #[ignore = "requires a local Steam installation"]
    fn finds_steam_cover() {
        let root = crate::steam::steam_root().expect("Steam root");
        let cover = find_steam_cover(&root, 1808500);
        assert!(cover.is_some(), "ARC Raiders cover not found");
        assert!(cover.expect("cover").exists());
    }

    #[test]
    fn missing_cover_returns_none() {
        assert!(find_steam_cover(Path::new("does-not-exist"), 1).is_none());
    }

    #[test]
    fn manual_game_uses_executable_name() {
        let entry = crate::config::ManualGame {
            name: "Custom".into(),
            executable: r"C:\Games\Custom\custom.exe".into(),
            ..crate::config::ManualGame::default()
        };
        let game = super::Game::manual(&entry).expect("manual game");
        assert_eq!(game.process, "custom.exe");
        assert_eq!(game.source_label(), "Manual");
        assert_eq!(
            game.exe_path.as_deref(),
            Some(r"C:\Games\Custom\custom.exe")
        );
    }
}
