use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GameSource {
    Steam { appid: u32 },
    Riot { product: String },
}

#[derive(Clone, Debug)]
pub struct Game {
    pub id: String,
    pub name: String,
    pub source: GameSource,
    pub process: String,
    pub install_dir: PathBuf,
    pub size_on_disk: u64,
    pub icon: Option<PathBuf>,
}

impl Game {
    pub fn appid(&self) -> Option<u32> {
        match self.source {
            GameSource::Steam { appid } => Some(appid),
            GameSource::Riot { .. } => None,
        }
    }

    pub fn source_label(&self) -> &'static str {
        match self.source {
            GameSource::Steam { .. } => "Steam",
            GameSource::Riot { .. } => "Riot",
        }
    }

    pub fn meta_label(&self) -> String {
        match &self.source {
            GameSource::Steam { appid } => format!("App {appid}"),
            GameSource::Riot { product } => product.replace('_', " "),
        }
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
}
