use serde::{Deserialize, Serialize};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

pub const CONFIG_TEMPLATE: &str = include_str!("../config.example.toml");

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    Dark,
    Light,
}

impl Theme {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Dark => "Dark",
            Self::Light => "Light",
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct GeneralConfig {
    pub theme: Theme,
    pub refresh_ms: u64,
    pub auto_apply: bool,
    pub confirm_restore: bool,
    pub start_with_windows: bool,
    pub start_minimized: bool,
    pub close_to_tray: bool,
}

impl Default for GeneralConfig {
    fn default() -> Self {
        Self {
            theme: Theme::Dark,
            refresh_ms: 1500,
            auto_apply: false,
            confirm_restore: true,
            start_with_windows: false,
            start_minimized: false,
            close_to_tray: true,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Default)]
#[serde(default)]
pub struct WindowArea {
    pub monitor: usize,
    pub device: String,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

impl WindowArea {
    pub fn is_full_monitor(&self) -> bool {
        self.width == 0 || self.height == 0
    }

    pub fn clamp_to(&mut self, monitor_width: i32, monitor_height: i32) {
        if self.is_full_monitor() {
            self.x = 0;
            self.y = 0;
            self.width = 0;
            self.height = 0;
            return;
        }
        self.width = self.width.clamp(1, monitor_width.max(1) as u32);
        self.height = self.height.clamp(1, monitor_height.max(1) as u32);
        let max_x = (monitor_width - self.width as i32).max(0);
        let max_y = (monitor_height - self.height as i32).max(0);
        self.x = self.x.clamp(0, max_x);
        self.y = self.y.clamp(0, max_y);
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(default)]
pub struct WindowSettings {
    pub width: u32,
    pub height: u32,
    pub area: Option<WindowArea>,
    pub topmost: bool,
    pub remove_menu: bool,
    pub strip_extra_styles: bool,
    pub hide_taskbar: bool,
    pub hide_cursor: bool,
    pub mute_background: bool,
}

impl Default for WindowSettings {
    fn default() -> Self {
        Self {
            width: 0,
            height: 0,
            area: None,
            topmost: false,
            remove_menu: false,
            strip_extra_styles: true,
            hide_taskbar: false,
            hide_cursor: false,
            mute_background: false,
        }
    }
}

impl WindowSettings {
    pub fn normalize(&mut self) {
        self.width = self.width.min(16_384);
        self.height = self.height.min(16_384);
        if let Some(area) = &mut self.area {
            area.width = area.width.min(16_384);
            area.height = area.height.min(16_384);
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct HotkeysConfig {
    pub enabled: bool,
    pub toggle_foreground: String,
    pub restore_foreground: String,
}

impl Default for HotkeysConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            toggle_foreground: "Ctrl+Alt+B".into(),
            restore_foreground: "Ctrl+Alt+R".into(),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Favorite {
    pub name: String,
    pub process: String,
    pub title: String,
    pub game_id: Option<String>,
    pub appid: Option<u32>,
    pub install_dir: Option<String>,
    pub exe_path: Option<String>,
    pub area: Option<WindowArea>,
    pub width: u32,
    pub height: u32,
    pub topmost: bool,
    pub remove_menu: bool,
    pub strip_extra_styles: bool,
    pub hide_taskbar: bool,
    pub hide_cursor: bool,
    pub mute_background: bool,
    pub enabled: bool,
}

impl Default for Favorite {
    fn default() -> Self {
        Self {
            name: String::new(),
            process: String::new(),
            title: String::new(),
            game_id: None,
            appid: None,
            install_dir: None,
            exe_path: None,
            area: None,
            width: 0,
            height: 0,
            topmost: false,
            remove_menu: false,
            strip_extra_styles: true,
            hide_taskbar: false,
            hide_cursor: false,
            mute_background: false,
            enabled: true,
        }
    }
}

impl Favorite {
    pub fn settings(&self) -> WindowSettings {
        WindowSettings {
            width: self.width,
            height: self.height,
            area: self.area.clone(),
            topmost: self.topmost,
            remove_menu: self.remove_menu,
            strip_extra_styles: self.strip_extra_styles,
            hide_taskbar: self.hide_taskbar,
            hide_cursor: self.hide_cursor,
            mute_background: self.mute_background,
        }
    }

    pub fn matches(&self, title: &str, process: &str, exe_path: Option<&str>) -> bool {
        if !self.enabled {
            return false;
        }
        let process_filter = self.process.trim();
        let title_filter = self.title.trim();
        let path_filter = self.exe_path.as_deref().unwrap_or("").trim();
        if process_filter.is_empty() && title_filter.is_empty() && path_filter.is_empty() {
            // Library profiles for Steam games have no process or executable
            // until a window has been picked for them. Fall back to the game's
            // install folder so such a profile still matches the game.
            let Some(root) = self
                .install_dir
                .as_deref()
                .map(str::trim)
                .filter(|dir| !dir.is_empty())
            else {
                return false;
            };
            return exe_path.is_some_and(|candidate| path_is_under(candidate, Path::new(root)));
        }
        if !path_filter.is_empty() {
            let Some(candidate) = exe_path else {
                return false;
            };
            if !paths_equal(candidate, path_filter) {
                return false;
            }
        }
        if !process_filter.is_empty() && !process.eq_ignore_ascii_case(process_filter) {
            return false;
        }
        if !title_filter.is_empty() && !title.to_lowercase().contains(&title_filter.to_lowercase())
        {
            return false;
        }
        true
    }

    /// True when a saved executable path is recorded but is no longer on disk,
    /// which means the profile is waiting for a re-detect.
    pub fn executable_missing(&self) -> bool {
        self.exe_path
            .as_deref()
            .map(str::trim)
            .filter(|path| !path.is_empty())
            .is_some_and(|path| !Path::new(path).is_file())
    }

    pub fn target_label(&self) -> String {
        if !self.process.trim().is_empty() {
            self.process.trim().to_string()
        } else if !self.title.trim().is_empty() {
            self.title.trim().to_string()
        } else if let Some(dir) = self
            .install_dir
            .as_deref()
            .map(str::trim)
            .filter(|dir| !dir.is_empty())
        {
            let name = Path::new(dir)
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_else(|| dir.to_string());
            format!("{name} folder")
        } else if let Some(appid) = self.appid {
            format!("Steam app {appid}")
        } else {
            "Any window".into()
        }
    }

    pub fn normalize(&mut self) {
        self.name = self.name.trim().to_string();
        self.process = self.process.trim().to_string();
        self.title = self.title.trim().to_string();
        let empty_path = self
            .exe_path
            .as_deref()
            .is_some_and(|path| path.trim().is_empty());
        if empty_path {
            self.exe_path = None;
        } else if let Some(path) = &mut self.exe_path {
            *path = path.trim().to_string();
        }
        self.width = self.width.min(16_384);
        self.height = self.height.min(16_384);
        if let Some(area) = &mut self.area {
            area.width = area.width.min(16_384);
            area.height = area.height.min(16_384);
        }
        if self.name.is_empty() {
            self.name = if !self.process.is_empty() {
                self.process.clone()
            } else if !self.title.is_empty() {
                self.title.clone()
            } else {
                "Untitled profile".into()
            };
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(default)]
pub struct ManualGame {
    pub name: String,
    pub executable: String,
    pub args: String,
    pub install_dir: String,
    pub icon: String,
}

fn paths_equal(left: &str, right: &str) -> bool {
    let left = left.replace('/', "\\");
    let right = right.replace('/', "\\");
    left.eq_ignore_ascii_case(&right)
}

/// True when `path` is `root` itself or sits inside it, ignoring case and
/// separators. Used to attach a profile to every window started from a game's
/// install folder.
pub(crate) fn path_is_under(path: &str, root: &Path) -> bool {
    let path = path.replace('/', "\\").to_ascii_lowercase();
    let root = root.to_string_lossy().replace('/', "\\");
    let root = root.trim_end_matches('\\').to_ascii_lowercase();
    if root.is_empty() {
        return false;
    }
    path == root
        || path
            .strip_prefix(&root)
            .is_some_and(|suffix| suffix.starts_with('\\'))
}

impl ManualGame {
    pub fn normalize(&mut self) {
        self.name = self.name.trim().to_string();
        self.executable = self.executable.trim().to_string();
        self.args = self.args.trim().to_string();
        self.install_dir = self.install_dir.trim().to_string();
        self.icon = self.icon.trim().to_string();
        if self.name.is_empty() {
            self.name = std::path::Path::new(&self.executable)
                .file_stem()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_else(|| "Manual game".into());
        }
    }

    pub fn id(&self) -> String {
        let mut hash = 2166136261u32;
        for byte in self
            .executable
            .replace('/', "\\")
            .to_ascii_lowercase()
            .bytes()
        {
            hash ^= u32::from(byte);
            hash = hash.wrapping_mul(16777619);
        }
        format!("manual:{hash:08x}")
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Config {
    pub general: GeneralConfig,
    pub defaults: WindowSettings,
    pub hotkeys: HotkeysConfig,
    pub favorites: Vec<Favorite>,
    pub manual_games: Vec<ManualGame>,
}

impl Config {
    pub fn normalize(&mut self) {
        self.general.refresh_ms = self.general.refresh_ms.clamp(400, 10_000);
        self.defaults.normalize();
        for favorite in &mut self.favorites {
            favorite.normalize();
        }
        for game in &mut self.manual_games {
            game.normalize();
        }
    }
}

pub struct ConfigFile {
    pub path: PathBuf,
    pub config: Config,
}

pub fn config_dir() -> PathBuf {
    if let Some(appdata) = env::var_os("APPDATA") {
        PathBuf::from(appdata).join("Borderless")
    } else if let Some(home) = env::var_os("HOME") {
        PathBuf::from(home).join(".config").join("borderless")
    } else {
        PathBuf::from(".borderless")
    }
}

pub fn config_path() -> PathBuf {
    if let Some(path) = env::var_os("BORDERLESS_CONFIG") {
        return PathBuf::from(path);
    }
    config_dir().join("config.toml")
}

impl ConfigFile {
    pub fn load_or_init() -> (Self, Option<String>) {
        let path = config_path();

        if let Some(parent) = path.parent() {
            if let Err(error) = fs::create_dir_all(parent) {
                return (
                    Self {
                        path,
                        config: Config::default(),
                    },
                    Some(format!("Could not create config directory: {error}")),
                );
            }
        }

        if !path.exists() {
            let note = match fs::write(&path, CONFIG_TEMPLATE) {
                Ok(()) => format!("Created default config at {}", path.display()),
                Err(error) => format!("Could not write config: {error}"),
            };
            return (
                Self {
                    path,
                    config: Config::default(),
                },
                Some(note),
            );
        }

        match fs::read_to_string(&path) {
            Ok(text) => match toml::from_str::<Config>(&text) {
                Ok(mut config) => {
                    config.normalize();
                    (Self { path, config }, None)
                }
                Err(error) => {
                    let backup = path.with_extension("toml.broken");
                    let _ = fs::rename(&path, &backup);
                    let _ = fs::write(&path, CONFIG_TEMPLATE);
                    (
                        Self {
                            path,
                            config: Config::default(),
                        },
                        Some(format!(
                            "Config was invalid ({error}); reset to defaults. Old file: {}",
                            backup.display()
                        )),
                    )
                }
            },
            Err(error) => (
                Self {
                    path,
                    config: Config::default(),
                },
                Some(format!("Could not read config: {error}")),
            ),
        }
    }

    pub fn save(&self) -> Result<(), String> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent)
                .map_err(|error| format!("Could not create config directory: {error}"))?;
        }
        let body = toml::to_string_pretty(&self.config)
            .map_err(|error| format!("Could not serialize config: {error}"))?;
        let text = format!(
            "# RustBorderless - configuration\n\
             # Generated by RustBorderless; comments are not preserved on save.\n\n{body}"
        );
        let temporary = self.path.with_extension("toml.tmp");
        fs::write(&temporary, text)
            .map_err(|error| format!("Could not write {}: {error}", temporary.display()))?;
        if let Err(error) = fs::rename(&temporary, &self.path) {
            let _ = fs::remove_file(&temporary);
            return Err(format!(
                "Could not replace {}: {error}",
                self.path.display()
            ));
        }
        Ok(())
    }

    pub fn reload(&mut self) -> Result<(), String> {
        let text = fs::read_to_string(&self.path)
            .map_err(|error| format!("Could not read {}: {error}", self.path.display()))?;
        let mut config: Config = toml::from_str(&text)
            .map_err(|error| format!("Could not parse {}: {error}", self.path.display()))?;
        config.normalize();
        self.config = config;
        Ok(())
    }

    pub fn reset(&mut self) -> Result<(), String> {
        self.config = Config::default();
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent)
                .map_err(|error| format!("Could not create config directory: {error}"))?;
        }
        fs::write(&self.path, CONFIG_TEMPLATE)
            .map_err(|error| format!("Could not write {}: {error}", self.path.display()))
    }
}

#[cfg(test)]
mod tests {
    use super::{Config, Favorite, CONFIG_TEMPLATE};

    #[test]
    fn template_is_valid_toml() {
        let config: Config = toml::from_str(CONFIG_TEMPLATE).expect("template should parse");
        assert_eq!(config.general.refresh_ms, 1500);
        assert!(config.defaults.strip_extra_styles);
        assert!(!config.defaults.hide_taskbar);
        assert!(!config.defaults.hide_cursor);
        assert!(!config.defaults.mute_background);
        assert!(config.favorites.is_empty());
        assert!(config.general.close_to_tray);
    }

    #[test]
    fn favorite_matching_can_require_an_executable_path() {
        let favorite = Favorite {
            name: "Path".into(),
            process: "game.exe".into(),
            exe_path: Some(r"C:\Games\One\game.exe".into()),
            ..Favorite::default()
        };
        assert!(favorite.matches("Game", "game.exe", Some(r"c:/games/one/GAME.EXE")));
        assert!(!favorite.matches("Game", "game.exe", Some(r"C:\Games\Two\game.exe")));
        assert!(!favorite.matches("Game", "game.exe", None));
    }

    #[test]
    fn manual_game_id_is_stable_and_case_insensitive() {
        let mut game = super::ManualGame {
            executable: r"C:\Games\One\Game.exe".into(),
            ..super::ManualGame::default()
        };
        let first = game.id();
        game.executable = r"c:/games/one/game.exe".into();
        assert_eq!(first, game.id());
    }

    #[test]
    fn favorite_without_filters_never_matches() {
        let favorite = Favorite::default();
        assert!(!favorite.matches("Any Window", "any.exe", None));
    }

    #[test]
    fn favorite_without_filters_matches_its_install_folder() {
        // A Steam library profile has no process/exe until a window is picked.
        let favorite = Favorite {
            name: "Icarus".into(),
            install_dir: Some(r"D:\SteamLibrary\steamapps\common\Icarus".into()),
            ..Favorite::default()
        };
        let exe = r"d:\steamlibrary\steamapps\common\icarus\Icarus\Binaries\Win64\Icarus-Win64-Shipping.exe";
        assert!(favorite.matches(
            "Icarus-3.0.39.161024-Shipping-DangerousHorizons",
            "Icarus-Win64-Shipping.exe",
            Some(exe)
        ));
        assert!(!favorite.matches("Icarus", "Icarus-Win64-Shipping.exe", None));
        assert!(!favorite.matches("Other", "other.exe", Some(r"C:\Games\Other\other.exe")));
        assert!(!favorite.matches(
            "Icarus",
            "other.exe",
            Some(r"D:\SteamLibrary\steamapps\common\Icarus2\other.exe")
        ));
    }

    #[test]
    fn install_folder_match_ignores_trailing_separator() {
        let favorite = Favorite {
            install_dir: Some(r"D:\Games\Icarus\".into()),
            ..Favorite::default()
        };
        assert!(favorite.matches("", "i.exe", Some(r"d:/games/icarus/bin/i.exe")));
        assert!(!favorite.matches("", "i.exe", Some(r"D:\Games\IcarusOld\i.exe")));
    }

    #[test]
    fn executable_missing_only_for_paths_that_are_gone() {
        let missing = Favorite {
            exe_path: Some(r"C:\Games\Gone\gone.exe".into()),
            ..Favorite::default()
        };
        assert!(missing.executable_missing());

        let existing = Favorite {
            exe_path: Some(
                std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                    .join("Cargo.toml")
                    .to_string_lossy()
                    .into_owned(),
            ),
            ..Favorite::default()
        };
        assert!(!existing.executable_missing());

        assert!(!Favorite::default().executable_missing());
    }

    #[test]
    fn favorite_matching_is_case_insensitive() {
        let favorite = Favorite {
            name: "Example".into(),
            process: "Example.EXE".into(),
            title: "example".into(),
            ..Favorite::default()
        };
        assert!(favorite.matches("An EXAMPLE Game", "example.exe", None));
        assert!(!favorite.matches("Other", "example.exe", None));
        assert!(!favorite.matches("An EXAMPLE Game", "other.exe", None));
    }

    #[test]
    fn area_clamps_to_monitor() {
        let mut area = super::WindowArea {
            monitor: 1,
            device: "display".into(),
            x: 900,
            y: 900,
            width: 6000,
            height: 2000,
        };
        area.clamp_to(5120, 1440);
        assert_eq!(area.width, 5120);
        assert_eq!(area.height, 1440);
        assert_eq!(area.x, 0);
        assert_eq!(area.y, 0);

        area.width = 0;
        area.height = 0;
        area.clamp_to(5120, 1440);
        assert!(area.is_full_monitor());
        assert_eq!((area.x, area.y), (0, 0));
    }

    #[test]
    fn config_roundtrips() {
        let mut config = Config::default();
        config.favorites.push(Favorite {
            name: "Test".into(),
            process: "test.exe".into(),
            ..Favorite::default()
        });
        let text = toml::to_string_pretty(&config).expect("serialize");
        let parsed: Config = toml::from_str(&text).expect("parse");
        assert_eq!(parsed.favorites.len(), 1);
        assert_eq!(parsed.favorites[0].process, "test.exe");
    }

    #[test]
    fn config_file_saves_and_reloads() {
        let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join(format!(
                "borderless-config-test-{}.toml",
                std::process::id()
            ));
        let mut file = super::ConfigFile {
            path: path.clone(),
            config: Config::default(),
        };
        file.config.defaults.hide_taskbar = true;
        file.save().expect("save config");

        let mut loaded = super::ConfigFile {
            path: path.clone(),
            config: Config::default(),
        };
        loaded.reload().expect("reload config");
        assert!(loaded.config.defaults.hide_taskbar);

        let _ = std::fs::remove_file(path.with_extension("toml.tmp"));
        let _ = std::fs::remove_file(path);
    }
}
