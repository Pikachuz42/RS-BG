use std::collections::{HashMap, HashSet, VecDeque};
use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use eframe::egui;

use crate::audio::AudioMute;
use crate::config::{Config, ConfigFile, Favorite, ManualGame, Theme, WindowArea, WindowSettings};
use crate::effects::{CursorHider, TaskbarHider};
use crate::geometry::Rect;
use crate::hotkeys::{HotkeyEvent, HotkeyManager};
use crate::library::{Game, GameSource};
use crate::riot;
use crate::startup;
use crate::steam;
use crate::tray::{TrayEvent, TrayIcon};
use crate::win::{self, ApplyOptions, WindowInfo, WindowSnapshot};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Library,
    Windows,
    Profiles,
    Settings,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusKind {
    Info,
    Success,
    Warning,
    Error,
}

#[derive(Clone, Debug)]
pub struct LogEntry {
    pub at: Instant,
    pub message: String,
    pub kind: StatusKind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LaunchPhase {
    Waiting,
    ChooseWindow,
    Failed(String),
}

/// A window that has been made borderless and is kept that way.
///
/// The watch lives as long as the window is managed: games can reset their
/// window to their own size/style at any time (Phasmophobia does it when a
/// lobby or level loads), and the watch puts the applied state back.
pub struct WindowWatch {
    pub settings: WindowSettings,
    pub next: Instant,
    pub attempts: u32,
}

/// How many times in a row a window may be re-applied before giving up.
const REAPPLY_MAX_ATTEMPTS: u32 = 5;

pub struct PendingLaunch {
    pub game_id: String,
    pub appid: Option<u32>,
    pub game_name: String,
    pub install_dir: PathBuf,
    pub expected_process: String,
    pub profile_index: Option<usize>,
    pub settings: WindowSettings,
    pub baseline: HashSet<isize>,
    pub candidates: Vec<WindowInfo>,
    pub started: Instant,
    pub last_poll: Instant,
    pub phase: LaunchPhase,
    /// Process name of the window that looks like the game, once one is seen.
    pub detected: Option<String>,
    /// Key and first-sighting time of the current best candidate.
    pub best_key: Option<isize>,
    pub best_since: Instant,
}

/// How long the best-looking window must stay put before it is applied and
/// written to the profile. Gives a launcher time to hand over to the game.
const AUTO_DETECT_SETTLE: Duration = Duration::from_millis(2500);

/// After this long without a confident pick, offer the manual window list.
const PICKER_FALLBACK_AFTER: Duration = Duration::from_secs(8);

pub struct BorderlessApp {
    pub config_file: ConfigFile,
    pub windows: Vec<WindowInfo>,
    pub steam_games: Vec<Game>,
    pub steam_error: Option<String>,
    pub game_search: String,
    pub selected_game: Option<String>,
    pub library_edit: WindowSettings,
    pub pending_launch: Option<PendingLaunch>,
    pub watchers: HashMap<isize, WindowWatch>,
    pub game_icons: HashMap<String, Option<egui::TextureHandle>>,
    pub tray: Option<TrayIcon>,
    pub repaint_ticker: Option<thread::JoinHandle<()>>,
    pub repaint_stop: Arc<AtomicBool>,
    pub hide_on_start: bool,
    pub force_exit: bool,
    pub show_add_game: bool,
    pub manual_draft: ManualGame,
    pub manual_edit_index: Option<usize>,
    pub tab: Tab,
    pub search: String,
    pub selected_window: Option<isize>,
    pub selected_favorite: Option<usize>,
    pub favorite_draft: Option<Favorite>,
    pub edit: WindowSettings,
    pub favorite_name: String,
    pub snapshots: HashMap<isize, WindowSnapshot>,
    pub auto_applied: HashSet<isize>,
    pub taskbar_users: HashSet<isize>,
    pub cursor_users: HashSet<isize>,
    pub taskbar: TaskbarHider,
    pub cursor: CursorHider,
    pub mute: AudioMute,
    pub last_audio_sync: Instant,
    pub hotkeys: HotkeyManager,
    pub last_refresh: Instant,
    pub status: LogEntry,
    pub log: VecDeque<LogEntry>,
    pub applied_theme: Option<Theme>,
    pub dirty: bool,
    pub pending_restore: Option<isize>,
    pub pending_reset: bool,
    pub show_about: bool,
}

impl BorderlessApp {
    pub fn new(cc: &eframe::CreationContext<'_>, start_minimized: bool) -> Self {
        let (config_file, note) = ConfigFile::load_or_init();
        let hotkeys = HotkeyManager::start(&config_file.config.hotkeys);
        let (tray, tray_error) = match TrayIcon::start(cc.egui_ctx.clone()) {
            Ok(tray) => (Some(tray), None),
            Err(error) => (None, Some(error)),
        };
        let hide_on_start = start_minimized && tray.is_some();
        let mut app = Self {
            config_file,
            windows: Vec::new(),
            steam_games: Vec::new(),
            steam_error: None,
            game_search: String::new(),
            selected_game: None,
            library_edit: WindowSettings::default(),
            pending_launch: None,
            watchers: HashMap::new(),
            game_icons: HashMap::new(),
            tray,
            repaint_ticker: None,
            repaint_stop: Arc::new(AtomicBool::new(false)),
            hide_on_start,
            force_exit: false,
            show_add_game: false,
            manual_draft: ManualGame::default(),
            manual_edit_index: None,
            tab: Tab::Library,
            search: String::new(),
            selected_window: None,
            selected_favorite: None,
            favorite_draft: None,
            edit: WindowSettings::default(),
            favorite_name: String::new(),
            snapshots: HashMap::new(),
            auto_applied: HashSet::new(),
            taskbar_users: HashSet::new(),
            cursor_users: HashSet::new(),
            taskbar: TaskbarHider::new(),
            cursor: CursorHider::new(),
            mute: AudioMute::new(),
            last_audio_sync: Instant::now() - Duration::from_secs(60),
            hotkeys,
            last_refresh: Instant::now() - Duration::from_secs(60),
            status: LogEntry {
                at: Instant::now(),
                message: "Ready.".into(),
                kind: StatusKind::Info,
            },
            log: VecDeque::new(),
            applied_theme: None,
            dirty: false,
            pending_restore: None,
            pending_reset: false,
            show_about: false,
        };

        let theme = app.theme();
        crate::ui::apply_theme(&cc.egui_ctx, theme);
        app.applied_theme = Some(theme);
        app.refresh_windows();
        app.reload_library();
        if app.steam_games.is_empty() {
            app.tab = Tab::Windows;
        } else if let Some(game) = app.steam_games.first() {
            let id = game.id.clone();
            app.select_game(id);
        }
        app.poll_hotkeys();

        if let Some(note) = note {
            app.log(note, StatusKind::Info);
        }
        if let Some(error) = tray_error {
            app.log(
                format!("Tray icon unavailable: {error}"),
                StatusKind::Warning,
            );
            if start_minimized {
                cc.egui_ctx
                    .send_viewport_cmd(egui::ViewportCommand::Visible(true));
            }
        }
        if app.config_file.config.general.start_with_windows
            && !startup::is_current(app.config_file.config.general.start_minimized)
        {
            if let Err(error) =
                startup::set_enabled(true, app.config_file.config.general.start_minimized)
            {
                app.log(
                    format!("Could not enable Windows startup: {error}"),
                    StatusKind::Error,
                );
            }
        }

        let stop = app.repaint_stop.clone();
        let context = cc.egui_ctx.clone();
        app.repaint_ticker = Some(thread::spawn(move || {
            while !stop.load(Ordering::Relaxed) {
                context.request_repaint();
                thread::sleep(Duration::from_millis(200));
            }
        }));

        app
    }

    pub fn config(&self) -> &Config {
        &self.config_file.config
    }

    pub fn theme(&self) -> Theme {
        self.config_file.config.general.theme
    }

    pub fn selected_info(&self) -> Option<&WindowInfo> {
        let key = self.selected_window?;
        self.windows.iter().find(|window| window.key() == key)
    }

    pub fn filtered_windows(&self) -> Vec<WindowInfo> {
        let needle = self.search.trim().to_lowercase();
        self.windows
            .iter()
            .filter(|window| {
                needle.is_empty()
                    || window.title.to_lowercase().contains(&needle)
                    || window.process.to_lowercase().contains(&needle)
            })
            .cloned()
            .collect()
    }

    pub fn reload_library(&mut self) {
        let mut games = Vec::new();
        let mut errors = Vec::new();
        match steam::discover_games() {
            Ok(mut found) => games.append(&mut found),
            Err(error) => errors.push(format!("Steam: {error}")),
        }
        games.extend(riot::discover_games());
        games.extend(
            self.config_file
                .config
                .manual_games
                .iter()
                .filter_map(Game::manual),
        );
        games.sort_by_key(|game| game.name.to_lowercase());
        self.steam_games = games;
        self.game_icons.clear();
        self.steam_error = if self.steam_games.is_empty() {
            Some(if errors.is_empty() {
                "No local Steam, Riot, or manual games were found.".to_string()
            } else {
                errors.join("  ")
            })
        } else {
            None
        };
        if !self
            .selected_game
            .as_ref()
            .is_some_and(|id| self.steam_games.iter().any(|game| &game.id == id))
        {
            self.selected_game = None;
        }
        if self.selected_game.is_none() {
            if let Some(id) = self.steam_games.first().map(|game| game.id.clone()) {
                self.select_game(id);
            }
        }
    }

    pub fn selected_game_info(&self) -> Option<&Game> {
        let id = self.selected_game.as_deref()?;
        self.steam_games.iter().find(|game| game.id == id)
    }

    pub fn game_icon(&mut self, ctx: &egui::Context, game: &Game) -> Option<egui::TextureHandle> {
        if let Some(cached) = self.game_icons.get(&game.id) {
            return cached.clone();
        }
        let texture = game.icon.as_deref().and_then(|path| load_icon(ctx, path));
        self.game_icons.insert(game.id.clone(), texture.clone());
        texture
    }

    pub fn filtered_games(&self) -> Vec<Game> {
        let needle = self.game_search.trim().to_lowercase();
        self.steam_games
            .iter()
            .filter(|game| {
                needle.is_empty()
                    || game.name.to_lowercase().contains(&needle)
                    || game.meta_label().to_lowercase().contains(&needle)
                    || game.source_label().to_lowercase().contains(&needle)
            })
            .cloned()
            .collect()
    }

    pub fn select_game(&mut self, id: impl Into<String>) {
        self.selected_game = Some(id.into());
        self.tab = Tab::Library;
        self.load_library_edit();
    }

    pub fn profile_for_game(&self, game: &Game) -> Option<usize> {
        self.config().favorites.iter().position(|favorite| {
            favorite.game_id.as_deref() == Some(game.id.as_str())
                || (game.appid().is_some() && favorite.appid == game.appid())
        })
    }

    fn load_library_edit(&mut self) {
        let Some(game) = self.selected_game_info() else {
            return;
        };
        let mut settings = self
            .profile_for_game(game)
            .and_then(|index| self.config().favorites.get(index))
            .map(Favorite::settings)
            .unwrap_or_else(|| self.config_file.config.defaults.clone());
        if settings.area.is_none() {
            settings.area = Some(self.default_area());
        }
        self.library_edit = settings;
    }

    fn launch_game(&self, game: &Game) -> Result<(), String> {
        match &game.source {
            GameSource::Steam { appid } => steam::launch(*appid),
            GameSource::Riot { product } => riot::launch(product),
            GameSource::Manual { executable, args } => Command::new(executable)
                .args(args)
                .spawn()
                .map(|_| ())
                .map_err(|error| format!("Could not launch '{executable}': {error}")),
        }
    }

    fn default_area(&self) -> WindowArea {
        let monitors = win::monitors();
        let monitor = monitors
            .iter()
            .find(|monitor| monitor.primary)
            .or_else(|| monitors.first());
        match monitor {
            Some(monitor) => WindowArea {
                monitor: monitor.index,
                device: monitor.device.clone(),
                ..WindowArea::default()
            },
            None => WindowArea::default(),
        }
    }

    pub fn launch_selected_game(&mut self) {
        let Some(game) = self.selected_game_info().cloned() else {
            self.log("Select a game first.", StatusKind::Error);
            return;
        };
        let baseline: HashSet<isize> = self.windows.iter().map(WindowInfo::key).collect();
        let mut profile_index = self.profile_for_game(&game);
        let settings = self.library_edit.clone();
        if let Some(index) = profile_index {
            if let Some(favorite) = self.config_file.config.favorites.get_mut(index) {
                favorite.game_id = Some(game.id.clone());
                favorite.appid = game.appid();
                favorite.install_dir = Some(game.install_dir.to_string_lossy().into_owned());
                if game.exe_path.is_some() {
                    favorite.exe_path = game.exe_path.clone();
                }
                if !game.process.is_empty() {
                    favorite.process = game.process.clone();
                }
                favorite.area = settings.area.clone();
                favorite.width = settings.width;
                favorite.height = settings.height;
                favorite.topmost = settings.topmost;
                favorite.remove_menu = settings.remove_menu;
                favorite.strip_extra_styles = settings.strip_extra_styles;
                favorite.hide_taskbar = settings.hide_taskbar;
                favorite.hide_cursor = settings.hide_cursor;
                favorite.mute_background = settings.mute_background;
            }
            let _ = self.config_file.save();
        } else if !game.process.is_empty() {
            let mut favorite = Favorite {
                name: game.name.clone(),
                process: game.process.clone(),
                game_id: Some(game.id.clone()),
                appid: game.appid(),
                install_dir: Some(game.install_dir.to_string_lossy().into_owned()),
                exe_path: game.exe_path.clone(),
                width: settings.width,
                height: settings.height,
                area: settings.area.clone(),
                topmost: settings.topmost,
                remove_menu: settings.remove_menu,
                strip_extra_styles: settings.strip_extra_styles,
                hide_taskbar: settings.hide_taskbar,
                hide_cursor: settings.hide_cursor,
                mute_background: settings.mute_background,
                enabled: true,
                ..Favorite::default()
            };
            favorite.normalize();
            self.config_file.config.favorites.push(favorite);
            profile_index = Some(self.config_file.config.favorites.len() - 1);
            let _ = self.config_file.save();
        }

        if let Err(error) = self.launch_game(&game) {
            self.log(error, StatusKind::Error);
            return;
        }
        self.pending_launch = Some(PendingLaunch {
            game_id: game.id.clone(),
            appid: game.appid(),
            game_name: game.name.clone(),
            install_dir: game.install_dir.clone(),
            expected_process: game.process.clone(),
            profile_index,
            settings,
            baseline,
            candidates: Vec::new(),
            started: Instant::now(),
            last_poll: Instant::now() - Duration::from_secs(1),
            phase: LaunchPhase::Waiting,
            detected: None,
            best_key: None,
            best_since: Instant::now(),
        });
        self.log(
            format!("Launching '{}'; waiting for its window.", game.name),
            StatusKind::Info,
        );
    }

    pub fn launch_selected_game_only(&mut self) {
        let Some(game) = self.selected_game_info().cloned() else {
            return;
        };
        match self.launch_game(&game) {
            Ok(()) => self.log(
                format!("Asked {} to launch '{}'.", game.source_label(), game.name),
                StatusKind::Success,
            ),
            Err(error) => self.log(error, StatusKind::Error),
        }
    }

    pub fn save_library_profile(&mut self) {
        let Some(game) = self.selected_game_info().cloned() else {
            return;
        };
        let mut settings = self.library_edit.clone();
        settings.normalize();
        if let Some(index) = self.profile_for_game(&game) {
            if let Some(favorite) = self.config_file.config.favorites.get_mut(index) {
                favorite.name = game.name.clone();
                favorite.game_id = Some(game.id.clone());
                favorite.appid = game.appid();
                favorite.install_dir = Some(game.install_dir.to_string_lossy().into_owned());
                if game.exe_path.is_some() {
                    favorite.exe_path = game.exe_path.clone();
                }
                if !game.process.is_empty() {
                    favorite.process = game.process.clone();
                }
                favorite.area = settings.area.clone();
                favorite.width = settings.width;
                favorite.height = settings.height;
                favorite.topmost = settings.topmost;
                favorite.remove_menu = settings.remove_menu;
                favorite.strip_extra_styles = settings.strip_extra_styles;
                favorite.hide_taskbar = settings.hide_taskbar;
                favorite.hide_cursor = settings.hide_cursor;
                favorite.mute_background = settings.mute_background;
            }
        } else {
            let mut favorite = Favorite {
                name: game.name.clone(),
                process: game.process.clone(),
                game_id: Some(game.id.clone()),
                appid: game.appid(),
                install_dir: Some(game.install_dir.to_string_lossy().into_owned()),
                exe_path: game.exe_path.clone(),
                width: settings.width,
                height: settings.height,
                area: settings.area.clone(),
                topmost: settings.topmost,
                remove_menu: settings.remove_menu,
                strip_extra_styles: settings.strip_extra_styles,
                hide_taskbar: settings.hide_taskbar,
                hide_cursor: settings.hide_cursor,
                mute_background: settings.mute_background,
                enabled: true,
                ..Favorite::default()
            };
            favorite.normalize();
            self.config_file.config.favorites.push(favorite);
        }
        self.auto_applied.clear();
        match self.config_file.save() {
            Ok(()) => self.log(
                format!("Saved a profile for '{}'.", game.name),
                StatusKind::Success,
            ),
            Err(error) => self.log(error, StatusKind::Error),
        }
        self.dirty = false;
    }

    /// Windows currently on screen that belong to `game`.
    fn game_windows(&self, game: &Game, profile: Option<&Favorite>) -> Vec<WindowInfo> {
        self.windows
            .iter()
            .filter(|window| !is_steam_window(window))
            .filter(|window| {
                profile.is_some_and(|profile| {
                    profile.matches(&window.title, &window.process, window.exe_path.as_deref())
                }) || window
                    .exe_path
                    .as_deref()
                    .is_some_and(|path| crate::config::path_is_under(path, &game.install_dir))
            })
            .cloned()
            .collect()
    }

    /// The window of `game` that is currently on screen, if the game is running.
    pub fn game_window(&self, game: &Game) -> Option<WindowInfo> {
        let profile = self
            .profile_for_game(game)
            .and_then(|index| self.config().favorites.get(index))
            .cloned();
        let windows = self.game_windows(game, profile.as_ref());
        pick_game_window(&windows, &game.name, profile.as_ref()).cloned()
    }

    /// Re-read the selected game's executable and write it into its profile.
    ///
    /// A running window is the best source and also gets the area applied; when
    /// the game is not running the executable is resolved from the install
    /// folder (the recorded path when it still exists).
    pub fn refresh_game_executable(&mut self) {
        let Some(game) = self.selected_game_info().cloned() else {
            self.log("Select a game first.", StatusKind::Error);
            return;
        };
        let profile_index = self.profile_for_game(&game);
        let profile = profile_index
            .and_then(|index| self.config().favorites.get(index))
            .cloned();
        let settings = self.library_edit.clone();

        if let Some(window) = self.game_window(&game) {
            let hwnd = window.hwnd;
            let key = window.key();
            let process = window.process.clone();
            write_profile(
                &mut self.config_file.config.favorites,
                profile_index,
                &ProfileDraft {
                    game_name: &game.name,
                    game_id: &game.id,
                    appid: game.appid(),
                    install_dir: &game.install_dir,
                    process: &window.process,
                    exe_path: window.exe_path.clone(),
                    settings: &settings,
                },
            );
            self.config_file.config.normalize();
            match self.config_file.save() {
                Ok(()) => self.log(
                    format!("Refreshed '{}' from the running {process}.", game.name),
                    StatusKind::Success,
                ),
                Err(error) => {
                    self.log(error, StatusKind::Error);
                    return;
                }
            }
            self.apply_to_window(hwnd, key, &settings, "Refreshed from running game");
            return;
        }

        let recorded = profile
            .as_ref()
            .and_then(|profile| profile.exe_path.clone());
        let Some(path) = resolve_game_executable(&game.install_dir, recorded.as_deref()) else {
            self.log(
                format!(
                    "Start '{}' once so its window can be detected, or check its install folder.",
                    game.name
                ),
                StatusKind::Error,
            );
            return;
        };
        let Some(process) = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
        else {
            self.log(
                "Could not read the game executable name.",
                StatusKind::Error,
            );
            return;
        };
        write_profile(
            &mut self.config_file.config.favorites,
            profile_index,
            &ProfileDraft {
                game_name: &game.name,
                game_id: &game.id,
                appid: game.appid(),
                install_dir: &game.install_dir,
                process: &process,
                exe_path: Some(path.to_string_lossy().into_owned()),
                settings: &settings,
            },
        );
        self.config_file.config.normalize();
        match self.config_file.save() {
            Ok(()) => self.log(
                format!("'{}' now uses {process}.", game.name),
                StatusKind::Success,
            ),
            Err(error) => self.log(error, StatusKind::Error),
        }
    }

    pub fn open_add_game(&mut self) {
        self.manual_draft = ManualGame::default();
        self.manual_edit_index = None;
        self.show_add_game = true;
    }

    pub fn edit_manual_game(&mut self, index: usize) {
        let Some(game) = self.config_file.config.manual_games.get(index).cloned() else {
            return;
        };
        self.manual_draft = game;
        self.manual_edit_index = Some(index);
        self.show_add_game = true;
    }

    pub fn save_manual_game(&mut self) {
        let mut draft = self.manual_draft.clone();
        draft.normalize();
        if draft.executable.is_empty() {
            self.log(
                "Choose an executable for the manual game.",
                StatusKind::Error,
            );
            return;
        }
        if let Some(index) = self.manual_edit_index {
            if let Some(slot) = self.config_file.config.manual_games.get_mut(index) {
                *slot = draft.clone();
            }
        } else {
            self.config_file.config.manual_games.push(draft.clone());
        }
        let id = draft.id();
        self.show_add_game = false;
        self.manual_draft = ManualGame::default();
        self.manual_edit_index = None;
        match self.config_file.save() {
            Ok(()) => {
                self.reload_library();
                self.select_game(id);
                self.log(
                    format!("Saved manual game '{}'.", draft.name),
                    StatusKind::Success,
                );
            }
            Err(error) => self.log(error, StatusKind::Error),
        }
    }

    pub fn delete_manual_game(&mut self, index: usize) {
        if index >= self.config_file.config.manual_games.len() {
            return;
        }
        let removed = self.config_file.config.manual_games.remove(index);
        match self.config_file.save() {
            Ok(()) => {
                self.reload_library();
                self.log(
                    format!("Removed manual game '{}'.", removed.name),
                    StatusKind::Info,
                );
            }
            Err(error) => self.log(error, StatusKind::Error),
        }
    }

    pub fn open_game_folder(&mut self) {
        let Some(game) = self.selected_game_info() else {
            return;
        };
        if let Err(error) = Command::new("explorer.exe").arg(&game.install_dir).spawn() {
            self.log(
                format!("Could not open game folder: {error}"),
                StatusKind::Error,
            );
        }
    }

    fn poll_reapply(&mut self) {
        if self.watchers.is_empty() {
            return;
        }
        let now = Instant::now();
        let due: Vec<(isize, WindowSettings)> = self
            .watchers
            .iter()
            .filter(|(_, watch)| now >= watch.next)
            .map(|(key, watch)| (*key, watch.settings.clone()))
            .collect();

        for (key, settings) in due {
            let Some(window) = self
                .windows
                .iter()
                .find(|window| window.key() == key)
                .cloned()
            else {
                // The window list is refreshed regularly; a missing window is
                // gone and its watch is dropped when the list is reloaded.
                continue;
            };
            if window.minimized {
                // Leave a minimized window alone until it comes back.
                if let Some(watch) = self.watchers.get_mut(&key) {
                    watch.next = now + Duration::from_millis(700);
                }
                continue;
            }
            let Some(target) = self.target_rect(&settings) else {
                // No area to check against; look again later.
                if let Some(watch) = self.watchers.get_mut(&key) {
                    watch.next = now + Duration::from_millis(700);
                }
                continue;
            };
            if window_is_applied(&window, &settings, target) {
                if let Some(watch) = self.watchers.get_mut(&key) {
                    watch.attempts = 0;
                    watch.next = now + Duration::from_millis(700);
                }
                continue;
            }
            let attempts = self
                .watchers
                .get(&key)
                .map(|watch| watch.attempts)
                .unwrap_or(0);
            if attempts >= REAPPLY_MAX_ATTEMPTS {
                self.watchers.remove(&key);
                self.log(
                    "The window kept resetting itself; stopped re-applying.",
                    StatusKind::Warning,
                );
                continue;
            }
            if let Some(watch) = self.watchers.get_mut(&key) {
                watch.attempts = attempts + 1;
                watch.next = now + Duration::from_millis(800);
            }
            self.apply_to_window(window.hwnd, key, &settings, "Re-applied after window reset");
            // apply_to_window installs a fresh watch; keep the attempt budget.
            if let Some(watch) = self.watchers.get_mut(&key) {
                watch.attempts = attempts + 1;
            }
        }
    }

    pub fn poll_launch(&mut self) {
        let Some(pending) = self.pending_launch.as_ref() else {
            return;
        };
        if pending.phase != LaunchPhase::Waiting && pending.phase != LaunchPhase::ChooseWindow {
            return;
        }
        if pending.last_poll.elapsed() < Duration::from_millis(500) {
            return;
        }
        if pending.started.elapsed() > Duration::from_secs(180) {
            let game_name = pending.game_name.clone();
            if let Some(pending) = &mut self.pending_launch {
                pending.phase =
                    LaunchPhase::Failed("Timed out waiting for the game window.".into());
            }
            self.log(
                format!("Timed out waiting for '{game_name}'."),
                StatusKind::Error,
            );
            return;
        }

        let (baseline, install_dir, expected_process, profile_index, started, game_name) = {
            let pending = self.pending_launch.as_ref().expect("pending launch");
            (
                pending.baseline.clone(),
                pending.install_dir.clone(),
                pending.expected_process.clone(),
                pending.profile_index,
                pending.started,
                pending.game_name.clone(),
            )
        };
        let windows = win::enumerate_windows();
        let profile = profile_index.and_then(|index| self.config().favorites.get(index).cloned());
        let candidates: Vec<WindowInfo> = windows
            .iter()
            .filter(|window| !baseline.contains(&window.key()))
            .filter(|window| !is_steam_window(window))
            .filter(|window| {
                let expected = !expected_process.is_empty()
                    && window.process.eq_ignore_ascii_case(&expected_process);
                profile.as_ref().is_some_and(|profile| {
                    profile.matches(&window.title, &window.process, window.exe_path.as_deref())
                }) || expected
                    || (expected_process.is_empty()
                        && window
                            .exe_path
                            .as_deref()
                            .is_some_and(|path| crate::config::path_is_under(path, &install_dir)))
            })
            .cloned()
            .collect();

        let best = pick_game_window(&candidates, &game_name, profile.as_ref());
        let now = Instant::now();
        let mut ready: Option<WindowInfo> = None;
        if let Some(window) = best {
            let exact = profile.as_ref().is_some_and(|profile| {
                !profile.process.trim().is_empty()
                    && profile.matches(&window.title, &window.process, window.exe_path.as_deref())
            });
            let key = window.key();
            if let Some(pending) = self.pending_launch.as_mut() {
                pending.detected = Some(window.process.clone());
                if pending.best_key == Some(key) {
                    if exact || now.duration_since(pending.best_since) >= AUTO_DETECT_SETTLE {
                        ready = Some(window.clone());
                    }
                } else {
                    pending.best_key = Some(key);
                    pending.best_since = now;
                }
            }
        } else if let Some(pending) = self.pending_launch.as_mut() {
            pending.best_key = None;
            pending.detected = None;
        }

        if let Some(window) = ready {
            let Some(pending) = self.pending_launch.take() else {
                return;
            };
            self.commit_launch_window(&pending, &window);
            self.log(
                format!(
                    "Detected {} and saved it to the '{}' profile.",
                    window.process, pending.game_name
                ),
                StatusKind::Success,
            );
            return;
        }

        if let Some(pending) = self.pending_launch.as_mut() {
            pending.candidates = candidates;
            pending.last_poll = now;
            if pending.phase == LaunchPhase::Waiting
                && !pending.candidates.is_empty()
                && started.elapsed() > PICKER_FALLBACK_AFTER
            {
                pending.phase = LaunchPhase::ChooseWindow;
            }
        }
        self.windows = windows;
    }

    pub fn choose_launch_window(&mut self, key: isize) {
        let Some(pending) = self.pending_launch.take() else {
            return;
        };
        let Some(window) = pending
            .candidates
            .iter()
            .find(|window| window.key() == key)
            .cloned()
        else {
            self.pending_launch = Some(pending);
            return;
        };
        self.commit_launch_window(&pending, &window);
        self.log(
            format!("Added '{}' to profiles.", pending.game_name),
            StatusKind::Success,
        );
    }

    /// Apply the launch settings to `window` and write its process and
    /// executable into the game's profile, so later launches match it exactly.
    fn commit_launch_window(&mut self, pending: &PendingLaunch, window: &WindowInfo) {
        update_profile_for_window(pending, window, &mut self.config_file.config.favorites);
        self.config_file.config.normalize();
        let _ = self.config_file.save();
        self.apply_to_window(window.hwnd, window.key(), &pending.settings, "Game launch");
    }

    pub fn cancel_launch(&mut self) {
        if let Some(pending) = self.pending_launch.take() {
            self.log(
                format!("Stopped waiting for '{}'.", pending.game_name),
                StatusKind::Info,
            );
        }
    }

    pub fn log(&mut self, message: impl Into<String>, kind: StatusKind) {
        let message = message.into();
        let entry = LogEntry {
            at: Instant::now(),
            message: message.clone(),
            kind,
        };
        self.status = entry.clone();
        self.log.push_front(entry);
        self.log.truncate(7);
        append_log_line(kind, &message);
    }

    pub fn log_path() -> PathBuf {
        crate::config::config_dir().join("borderless.log")
    }

    pub fn open_log(&mut self) {
        let path = Self::log_path();
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if !path.exists() {
            let _ = std::fs::write(&path, "RustBorderless diagnostics log\n");
        }
        if let Err(error) = Command::new("notepad.exe").arg(&path).spawn() {
            self.log(format!("Could not open log: {error}"), StatusKind::Error);
        }
    }

    pub fn diagnostics(&self) -> String {
        let version = env!("CARGO_PKG_VERSION");
        let selected = self
            .selected_game_info()
            .map(|game| format!("{} ({})", game.name, game.id))
            .unwrap_or_else(|| "none".into());
        format!(
            "RustBorderless {version}\nConfig: {}\nLog: {}\nWindows: {}\nSelected game: {}\nStartup: {} (hidden: {})\nClose to tray: {}\nLast status: {:?} {}",
            self.config_file.path.display(),
            Self::log_path().display(),
            self.windows.len(),
            selected,
            self.config_file.config.general.start_with_windows,
            self.config_file.config.general.start_minimized,
            self.config_file.config.general.close_to_tray,
            self.status.kind,
            self.status.message
        )
    }

    pub fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    pub fn select_window(&mut self, key: isize) {
        if self.selected_window == Some(key) {
            return;
        }
        self.selected_window = Some(key);
        self.load_edit_for_selected();
    }

    pub fn select_favorite(&mut self, index: usize) {
        if let Some(favorite) = self.config_file.config.favorites.get(index) {
            self.selected_favorite = Some(index);
            self.favorite_draft = Some(favorite.clone());
            self.tab = Tab::Profiles;
        }
    }

    pub fn new_favorite(&mut self) {
        let draft = if let Some(window) = self.selected_info().cloned() {
            Favorite {
                name: window.title.chars().take(48).collect(),
                process: window.process.clone(),
                title: String::new(),
                exe_path: window.exe_path.clone(),
                width: self.edit.width,
                height: self.edit.height,
                topmost: self.edit.topmost,
                remove_menu: self.edit.remove_menu,
                strip_extra_styles: self.edit.strip_extra_styles,
                hide_taskbar: self.edit.hide_taskbar,
                hide_cursor: self.edit.hide_cursor,
                mute_background: self.edit.mute_background,
                area: self.edit.area.clone(),
                enabled: true,
                ..Favorite::default()
            }
        } else {
            Favorite {
                name: "New profile".into(),
                ..Favorite::default()
            }
        };
        self.selected_favorite = None;
        self.favorite_draft = Some(draft);
        self.tab = Tab::Profiles;
    }

    pub fn save_favorite_draft(&mut self) {
        let Some(mut draft) = self.favorite_draft.clone() else {
            return;
        };
        draft.normalize();
        if let Some(index) = self.selected_favorite {
            if index < self.config_file.config.favorites.len() {
                self.config_file.config.favorites[index] = draft.clone();
            }
        } else {
            self.config_file.config.favorites.push(draft.clone());
            self.selected_favorite = Some(self.config_file.config.favorites.len() - 1);
        }
        self.favorite_draft = Some(draft.clone());
        self.auto_applied.clear();
        match self.config_file.save() {
            Ok(()) => self.log(
                format!("Saved profile '{}'.", draft.name),
                StatusKind::Success,
            ),
            Err(error) => self.log(error, StatusKind::Error),
        }
        self.dirty = false;
    }

    pub fn delete_favorite(&mut self, index: usize) {
        if index >= self.config_file.config.favorites.len() {
            return;
        }
        let removed = self.config_file.config.favorites.remove(index);
        self.selected_favorite = None;
        self.favorite_draft = None;
        self.auto_applied.clear();
        match self.config_file.save() {
            Ok(()) => self.log(
                format!("Deleted profile '{}'.", removed.name),
                StatusKind::Info,
            ),
            Err(error) => self.log(error, StatusKind::Error),
        }
        self.dirty = false;
    }

    pub fn save_current_as_favorite(&mut self) {
        let Some(window) = self.selected_info().cloned() else {
            return;
        };
        let name = if self.favorite_name.trim().is_empty() {
            window.title.clone()
        } else {
            self.favorite_name.trim().to_string()
        };
        let process = if window.process.starts_with("pid ") {
            String::new()
        } else {
            window.process.clone()
        };
        let title = if process.is_empty() {
            window.title.clone()
        } else {
            String::new()
        };
        let mut favorite = Favorite {
            name,
            process,
            title,
            exe_path: window.exe_path.clone(),
            area: self.edit.area.clone(),
            width: self.edit.width,
            height: self.edit.height,
            topmost: self.edit.topmost,
            remove_menu: self.edit.remove_menu,
            strip_extra_styles: self.edit.strip_extra_styles,
            hide_taskbar: self.edit.hide_taskbar,
            hide_cursor: self.edit.hide_cursor,
            mute_background: self.edit.mute_background,
            enabled: true,
            ..Favorite::default()
        };
        favorite.normalize();
        self.config_file.config.favorites.push(favorite.clone());
        self.favorite_name.clear();
        self.auto_applied.clear();
        match self.config_file.save() {
            Ok(()) => self.log(
                format!("Saved '{}' as a profile.", favorite.name),
                StatusKind::Success,
            ),
            Err(error) => self.log(error, StatusKind::Error),
        }
        self.dirty = false;
    }

    pub fn apply_favorite_to_selected(&mut self, index: usize) {
        let Some(favorite) = self.config_file.config.favorites.get(index).cloned() else {
            return;
        };
        if let Some(window) = self.selected_info().cloned() {
            let source = format!("Applied profile '{}'", favorite.name);
            self.apply_to_window(window.hwnd, window.key(), &favorite.settings(), &source);
        } else {
            self.log("Select a window first.", StatusKind::Error);
        }
    }

    pub fn apply_selected(&mut self) {
        let Some(window) = self.selected_info().cloned() else {
            return;
        };
        let settings = self.edit.clone();
        self.apply_to_window(window.hwnd, window.key(), &settings, "Applied borderless");
    }

    pub fn reapply_selected(&mut self) {
        let Some(window) = self.selected_info().cloned() else {
            return;
        };
        let settings = self.edit.clone();
        self.apply_to_window(
            window.hwnd,
            window.key(),
            &settings,
            "Re-applied borderless",
        );
    }

    fn apply_to_window(
        &mut self,
        hwnd: windows_sys::Win32::Foundation::HWND,
        key: isize,
        settings: &WindowSettings,
        source: &str,
    ) {
        let options = ApplyOptions {
            target: self.target_rect(settings),
            width: settings.width,
            height: settings.height,
            topmost: settings.topmost,
            remove_menu: settings.remove_menu,
            strip_extra_styles: settings.strip_extra_styles,
        };
        if let std::collections::hash_map::Entry::Vacant(entry) = self.snapshots.entry(key) {
            if let Some(snapshot) = win::snapshot(hwnd) {
                entry.insert(snapshot);
            }
        }
        let existing = self.snapshots.get(&key).copied();
        match win::apply(hwnd, &options, existing) {
            Ok((snapshot, message)) => {
                self.snapshots.insert(key, snapshot);
                self.apply_effects(key, hwnd, settings);
                let suffix = if settings.remove_menu {
                    " Menus were removed and cannot be restored."
                } else {
                    ""
                };
                self.log(format!("{source}: {message}.{suffix}"), StatusKind::Success);
                self.watchers.insert(
                    key,
                    WindowWatch {
                        settings: settings.clone(),
                        next: Instant::now() + Duration::from_millis(700),
                        attempts: 0,
                    },
                );
                self.reload_windows();
            }
            Err(error) => self.log(error, StatusKind::Error),
        }
    }

    fn target_rect(&self, settings: &WindowSettings) -> Option<Rect> {
        let area = settings.area.as_ref()?;
        let monitors = win::monitors();
        let monitor = monitors
            .iter()
            .find(|monitor| {
                !area.device.is_empty() && monitor.device.eq_ignore_ascii_case(&area.device)
            })
            .or_else(|| monitors.get(area.monitor))?;
        let mut area = area.clone();
        area.clamp_to(monitor.rect.w, monitor.rect.h);
        if area.is_full_monitor() {
            Some(monitor.rect)
        } else {
            Some(Rect::new(
                monitor.rect.x + area.x,
                monitor.rect.y + area.y,
                area.width as i32,
                area.height as i32,
            ))
        }
    }

    fn apply_effects(
        &mut self,
        key: isize,
        hwnd: windows_sys::Win32::Foundation::HWND,
        settings: &WindowSettings,
    ) {
        if settings.hide_taskbar {
            self.taskbar.hide();
            self.taskbar_users.insert(key);
        } else {
            self.taskbar_users.remove(&key);
            if self.taskbar_users.is_empty() {
                self.taskbar.show();
            }
        }

        if settings.hide_cursor {
            self.cursor.hide();
            self.cursor_users.insert(key);
        } else {
            self.cursor_users.remove(&key);
            if self.cursor_users.is_empty() {
                self.cursor.show();
            }
        }

        if settings.mute_background {
            self.mute.add(key, win::window_pid(hwnd));
        } else {
            self.mute.remove(key);
        }
        self.mute.sync(win::foreground_pid().unwrap_or(0));
        self.last_audio_sync = Instant::now();
    }

    fn remove_effects(&mut self, key: isize) {
        self.taskbar_users.remove(&key);
        if self.taskbar_users.is_empty() {
            self.taskbar.show();
        }
        self.cursor_users.remove(&key);
        if self.cursor_users.is_empty() {
            self.cursor.show();
        }
        self.mute.remove(key);
    }

    pub fn restore_selected(&mut self) {
        let Some(key) = self.selected_window else {
            return;
        };
        if self.config_file.config.general.confirm_restore {
            self.pending_restore = Some(key);
        } else {
            self.restore_key(key);
        }
    }

    pub fn restore_key(&mut self, key: isize) {
        self.watchers.remove(&key);
        let Some(window) = self
            .windows
            .iter()
            .find(|window| window.key() == key)
            .cloned()
        else {
            self.snapshots.remove(&key);
            self.remove_effects(key);
            self.pending_restore = None;
            return;
        };
        let Some(snapshot) = self.snapshots.remove(&key) else {
            self.log(
                "This window has no saved original state.",
                StatusKind::Error,
            );
            self.pending_restore = None;
            return;
        };
        match win::restore(window.hwnd, snapshot) {
            Ok(()) => {
                self.auto_applied.insert(key);
                self.remove_effects(key);
                self.log(format!("Restored '{}'.", window.title), StatusKind::Success);
                self.pending_restore = None;
                self.reload_windows();
            }
            Err(error) => {
                self.snapshots.insert(key, snapshot);
                self.log(error, StatusKind::Error);
            }
        }
    }

    pub fn restore_all(&mut self) {
        let keys: Vec<isize> = self.snapshots.keys().copied().collect();
        if keys.is_empty() {
            self.log("No managed windows to restore.", StatusKind::Info);
            return;
        }
        self.watchers.clear();
        for key in keys {
            self.restore_key(key);
        }
    }

    pub fn matching_profile(&self, window: &WindowInfo) -> Option<usize> {
        self.config().favorites.iter().position(|favorite| {
            favorite.matches(&window.title, &window.process, window.exe_path.as_deref())
        })
    }

    pub fn stop_managing_selected(&mut self) {
        let Some(window) = self.selected_info().cloned() else {
            return;
        };
        let mut disabled = None;
        if let Some(index) = self.matching_profile(&window) {
            if let Some(favorite) = self.config_file.config.favorites.get_mut(index) {
                favorite.enabled = false;
                disabled = Some(favorite.name.clone());
            }
            if let Err(error) = self.config_file.save() {
                self.log(error, StatusKind::Error);
            }
        }
        self.restore_key(window.key());
        if let Some(name) = disabled {
            self.log(
                format!("Disabled profile '{name}'; it will not auto-apply again."),
                StatusKind::Info,
            );
        }
    }

    pub fn toggle_topmost(&mut self, key: isize, topmost: bool) {
        let Some(window) = self
            .windows
            .iter()
            .find(|window| window.key() == key)
            .cloned()
        else {
            return;
        };
        match win::set_topmost(window.hwnd, topmost) {
            Ok(()) => {
                // Keep the watch in step so it does not undo the pin.
                if let Some(watch) = self.watchers.get_mut(&key) {
                    watch.settings.topmost = topmost;
                    watch.attempts = 0;
                    watch.next = Instant::now() + Duration::from_millis(700);
                }
                self.log(
                    format!(
                        "{} '{}'.",
                        if topmost { "Pinned" } else { "Unpinned" },
                        window.title
                    ),
                    StatusKind::Success,
                );
                self.reload_windows();
            }
            Err(error) => self.log(error, StatusKind::Error),
        }
    }

    pub fn save_config(&mut self) {
        self.config_file.config.normalize();
        match self.config_file.save() {
            Ok(()) => {
                self.dirty = false;
                self.log(
                    format!("Saved config to {}.", self.config_file.path.display()),
                    StatusKind::Success,
                );
            }
            Err(error) => self.log(error, StatusKind::Error),
        }
    }

    pub fn reload_config(&mut self) {
        match self.config_file.reload() {
            Ok(()) => {
                self.dirty = false;
                self.restart_hotkeys();
                self.auto_applied.clear();
                self.log("Reloaded config from disk.", StatusKind::Success);
                self.refresh_windows();
            }
            Err(error) => self.log(error, StatusKind::Error),
        }
    }

    pub fn reset_config(&mut self) {
        match self.config_file.reset() {
            Ok(()) => {
                self.dirty = false;
                self.restart_hotkeys();
                self.auto_applied.clear();
                self.pending_reset = false;
                self.log("Config reset to the template.", StatusKind::Success);
                self.refresh_windows();
            }
            Err(error) => self.log(error, StatusKind::Error),
        }
    }

    pub fn restart_hotkeys(&mut self) {
        self.hotkeys = HotkeyManager::start(&self.config_file.config.hotkeys);
        self.poll_hotkeys();
    }

    pub fn open_config_folder(&mut self) {
        if let Some(folder) = self.config_file.path.parent() {
            if let Err(error) = Command::new("explorer.exe").arg(folder).spawn() {
                self.log(
                    format!("Could not open config folder: {error}"),
                    StatusKind::Error,
                );
            }
        }
    }

    pub fn open_config_file(&mut self) {
        if let Err(error) = Command::new("notepad.exe")
            .arg(&self.config_file.path)
            .spawn()
        {
            self.log(
                format!("Could not open config file: {error}"),
                StatusKind::Error,
            );
        }
    }

    pub fn refresh_windows(&mut self) {
        self.reload_windows();
        self.auto_apply_favorites();
    }

    fn reload_windows(&mut self) {
        let previous = self.selected_window;
        self.windows = win::enumerate_windows();
        let keys: HashSet<isize> = self.windows.iter().map(WindowInfo::key).collect();
        self.auto_applied.retain(|key| keys.contains(key));
        self.snapshots.retain(|key, _| keys.contains(key));
        self.watchers.retain(|key, _| keys.contains(key));
        self.taskbar_users.retain(|key| keys.contains(key));
        self.cursor_users.retain(|key| keys.contains(key));
        if self.taskbar_users.is_empty() {
            self.taskbar.show();
        }
        if self.cursor_users.is_empty() {
            self.cursor.show();
        }
        self.mute.retain(&keys, win::foreground_pid().unwrap_or(0));
        if previous.is_some_and(|key| !keys.contains(&key)) {
            self.selected_window = None;
        }
        if self.selected_window.is_none() {
            self.selected_window = self.windows.first().map(WindowInfo::key);
            if self.selected_window.is_some() {
                self.load_edit_for_selected();
            }
        }
        self.last_refresh = Instant::now();
    }

    fn load_edit_for_selected(&mut self) {
        let Some(window) = self.selected_info().cloned() else {
            self.edit = self.config_file.config.defaults.clone();
            return;
        };
        let mut settings = self
            .config_file
            .config
            .favorites
            .iter()
            .find(|favorite| {
                favorite.matches(&window.title, &window.process, window.exe_path.as_deref())
            })
            .map(Favorite::settings)
            .unwrap_or_else(|| self.config_file.config.defaults.clone());
        if settings.area.is_none() {
            let monitors = win::monitors();
            if let Some(monitor) = monitors
                .iter()
                .find(|monitor| monitor.rect == window.monitor)
                .or_else(|| monitors.first())
            {
                let mut area = WindowArea {
                    monitor: monitor.index,
                    device: monitor.device.clone(),
                    ..WindowArea::default()
                };
                if settings.width > 0 && settings.height > 0 {
                    area.width = settings.width;
                    area.height = settings.height;
                    area.x = (monitor.rect.w - settings.width as i32) / 2;
                    area.y = (monitor.rect.h - settings.height as i32) / 2;
                    area.clamp_to(monitor.rect.w, monitor.rect.h);
                }
                settings.area = Some(area);
            }
        }
        self.edit = settings;
        self.favorite_name = window.title.chars().take(48).collect();
    }

    fn auto_apply_favorites(&mut self) {
        if !self.config_file.config.general.auto_apply {
            return;
        }
        let favorites = self.config_file.config.favorites.clone();
        let mut actions = Vec::new();
        for window in &self.windows {
            let key = window.key();
            if self.snapshots.contains_key(&key) || self.auto_applied.contains(&key) {
                continue;
            }
            if let Some(favorite) = favorites
                .iter()
                .find(|favorite| {
                    favorite.matches(&window.title, &window.process, window.exe_path.as_deref())
                })
                .cloned()
            {
                actions.push((window.hwnd, key, window.title.clone(), favorite));
            }
        }

        if actions.is_empty() {
            return;
        }

        let mut changed = false;
        for (hwnd, key, title, favorite) in actions {
            let settings = favorite.settings();
            let options = ApplyOptions {
                target: self.target_rect(&settings),
                width: settings.width,
                height: settings.height,
                topmost: settings.topmost,
                remove_menu: settings.remove_menu,
                strip_extra_styles: settings.strip_extra_styles,
            };
            if let std::collections::hash_map::Entry::Vacant(entry) = self.snapshots.entry(key) {
                if let Some(snapshot) = win::snapshot(hwnd) {
                    entry.insert(snapshot);
                }
            }
            let existing = self.snapshots.get(&key).copied();
            match win::apply(hwnd, &options, existing) {
                Ok((snapshot, message)) => {
                    self.snapshots.insert(key, snapshot);
                    self.auto_applied.insert(key);
                    self.apply_effects(key, hwnd, &settings);
                    self.log(
                        format!(
                            "Auto-applied '{}' to '{}': {message}.",
                            favorite.name, title
                        ),
                        StatusKind::Success,
                    );
                    self.watchers.insert(
                        key,
                        WindowWatch {
                            settings: settings.clone(),
                            next: Instant::now() + Duration::from_millis(700),
                            attempts: 0,
                        },
                    );
                    changed = true;
                }
                Err(error) => {
                    self.auto_applied.insert(key);
                    self.log(
                        format!("Auto-apply failed for '{title}': {error}"),
                        StatusKind::Error,
                    );
                }
            }
        }

        if changed {
            self.reload_windows();
        }
    }

    pub fn poll_hotkeys(&mut self) {
        loop {
            match self.hotkeys.try_recv() {
                Ok(HotkeyEvent::ToggleForeground) => self.toggle_foreground(),
                Ok(HotkeyEvent::RestoreForeground) => self.restore_foreground(),
                Ok(HotkeyEvent::Error(error)) => self.log(error, StatusKind::Error),
                Err(std::sync::mpsc::TryRecvError::Empty) => break,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => break,
            }
        }
    }

    fn foreground_target(&self) -> Option<isize> {
        let hwnd = win::foreground_window()?;
        if win::is_own_window(hwnd) {
            return None;
        }
        Some(hwnd as isize)
    }

    fn toggle_foreground(&mut self) {
        let Some(key) = self.foreground_target() else {
            self.log("No foreground window to toggle.", StatusKind::Info);
            return;
        };
        if self.snapshots.contains_key(&key) {
            self.restore_key(key);
            return;
        }
        let Some(window) = self
            .windows
            .iter()
            .find(|window| window.key() == key)
            .cloned()
        else {
            self.log(
                "Foreground window is not in the list yet.",
                StatusKind::Info,
            );
            self.refresh_windows();
            return;
        };
        let settings = self.config_file.config.defaults.clone();
        self.apply_to_window(window.hwnd, key, &settings, "Hotkey");
    }

    fn restore_foreground(&mut self) {
        let Some(key) = self.foreground_target() else {
            self.log("No foreground window to restore.", StatusKind::Info);
            return;
        };
        if self.snapshots.contains_key(&key) {
            self.restore_key(key);
        } else {
            self.log("Foreground window has no saved state.", StatusKind::Info);
        }
    }
}

impl eframe::App for BorderlessApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.poll_hotkeys();
        self.poll_tray(ui.ctx());
        if ui.ctx().input(|input| input.viewport().close_requested())
            && self.config_file.config.general.close_to_tray
            && self.tray.is_some()
            && !self.force_exit
        {
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.hide_to_tray(ui.ctx());
        }
        if self.hide_on_start {
            self.hide_on_start = false;
            win::hide_main_window();
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::Visible(false));
        }

        let theme = self.theme();
        if self.applied_theme != Some(theme) {
            crate::ui::apply_theme(ui.ctx(), theme);
            self.applied_theme = Some(theme);
        }

        if ui
            .ctx()
            .input(|input| input.modifiers.command && input.key_pressed(egui::Key::S))
        {
            self.save_config();
        }

        let refresh = Duration::from_millis(self.config().general.refresh_ms);
        if self.last_refresh.elapsed() >= refresh {
            self.refresh_windows();
        }
        self.poll_reapply();
        self.poll_launch();

        if self.mute.is_active() && self.last_audio_sync.elapsed() >= Duration::from_millis(700) {
            self.mute.sync(win::foreground_pid().unwrap_or(0));
            self.last_audio_sync = Instant::now();
        }

        crate::ui::draw(self, ui);
        ui.ctx().request_repaint_after(Duration::from_millis(200));
    }
}

impl BorderlessApp {
    pub fn hide_to_tray(&mut self, ctx: &egui::Context) {
        win::hide_main_window();
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        self.log("Minimized to the tray.", StatusKind::Info);
    }

    fn show_window(&mut self, ctx: &egui::Context) {
        win::show_main_window();
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
    }

    fn poll_tray(&mut self, ctx: &egui::Context) {
        let events: Vec<TrayEvent> = self
            .tray
            .as_ref()
            .map(|tray| std::iter::from_fn(|| tray.poll()).collect())
            .unwrap_or_default();
        for event in events {
            match event {
                TrayEvent::Show => self.show_window(ctx),
                TrayEvent::Hide => self.hide_to_tray(ctx),
                TrayEvent::RestoreAll => self.restore_all(),
                TrayEvent::Exit => {
                    self.force_exit = true;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
        }
    }

    pub fn apply_startup_settings(&mut self) {
        let enabled = self.config_file.config.general.start_with_windows;
        let minimized = self.config_file.config.general.start_minimized;
        match startup::set_enabled(enabled, minimized) {
            Ok(()) => self.log(
                if enabled {
                    "Windows startup enabled."
                } else {
                    "Windows startup disabled."
                },
                StatusKind::Success,
            ),
            Err(error) => self.log(error, StatusKind::Error),
        }
    }
}

impl Drop for BorderlessApp {
    fn drop(&mut self) {
        if self.dirty {
            let _ = self.config_file.save();
        }
        self.repaint_stop.store(true, Ordering::Relaxed);
        if let Some(ticker) = self.repaint_ticker.take() {
            let _ = ticker.join();
        }
        self.hotkeys.stop();
    }
}

fn rect_near(left: Rect, right: Rect) -> bool {
    (left.x - right.x).abs() <= 2
        && (left.y - right.y).abs() <= 2
        && (left.w - right.w).abs() <= 2
        && (left.h - right.h).abs() <= 2
}

/// True while `window` still looks the way the applied settings asked for.
fn window_is_applied(window: &WindowInfo, settings: &WindowSettings, target: Rect) -> bool {
    window.borderless && (!settings.topmost || window.topmost) && rect_near(window.rect, target)
}

fn append_log_line(kind: StatusKind, message: &str) {
    let path = BorderlessApp::log_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if path
        .metadata()
        .is_ok_and(|metadata| metadata.len() > 2 * 1024 * 1024)
    {
        let backup = path.with_extension("log.1");
        let _ = std::fs::remove_file(&backup);
        let _ = std::fs::rename(&path, backup);
    }
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0);
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(&path) {
        let _ = writeln!(file, "[{timestamp}] {kind:?} {message}");
    }
}

fn load_icon(ctx: &egui::Context, path: &Path) -> Option<egui::TextureHandle> {
    let image = image::open(path).ok()?;
    let rgba = image.to_rgba8();
    let thumbnail = image::imageops::thumbnail(&rgba, 96, 144);
    let color = egui::ColorImage::from_rgba_unmultiplied(
        [thumbnail.width() as usize, thumbnail.height() as usize],
        thumbnail.as_raw(),
    );
    Some(ctx.load_texture(
        format!("game-icon-{}", path.display()),
        color,
        egui::TextureOptions::LINEAR,
    ))
}

/// Write the detected window's identity and the launch settings into the
/// game's profile, creating the profile if the game did not have one yet.
fn update_profile_for_window(
    pending: &PendingLaunch,
    window: &WindowInfo,
    favorites: &mut Vec<Favorite>,
) {
    write_profile(
        favorites,
        pending.profile_index,
        &ProfileDraft {
            game_name: &pending.game_name,
            game_id: &pending.game_id,
            appid: pending.appid,
            install_dir: &pending.install_dir,
            process: &window.process,
            exe_path: window.exe_path.clone(),
            settings: &pending.settings,
        },
    );
}

/// Everything a game profile is made of.
pub(crate) struct ProfileDraft<'a> {
    pub game_name: &'a str,
    pub game_id: &'a str,
    pub appid: Option<u32>,
    pub install_dir: &'a Path,
    pub process: &'a str,
    pub exe_path: Option<String>,
    pub settings: &'a WindowSettings,
}

/// Create or update the profile that belongs to a game.
fn write_profile(
    favorites: &mut Vec<Favorite>,
    profile_index: Option<usize>,
    draft: &ProfileDraft<'_>,
) {
    let settings = draft.settings;
    if let Some(index) = profile_index {
        let Some(favorite) = favorites.get_mut(index) else {
            return;
        };
        favorite.game_id = Some(draft.game_id.to_string());
        favorite.appid = draft.appid;
        favorite.process = draft.process.to_string();
        favorite.title = String::new();
        favorite.exe_path = draft.exe_path.clone();
        favorite.install_dir = Some(draft.install_dir.to_string_lossy().into_owned());
        favorite.area = settings.area.clone();
        favorite.width = settings.width;
        favorite.height = settings.height;
        favorite.topmost = settings.topmost;
        favorite.remove_menu = settings.remove_menu;
        favorite.strip_extra_styles = settings.strip_extra_styles;
        favorite.hide_taskbar = settings.hide_taskbar;
        favorite.hide_cursor = settings.hide_cursor;
        favorite.mute_background = settings.mute_background;
        return;
    }

    let mut favorite = Favorite {
        name: draft.game_name.to_string(),
        process: draft.process.to_string(),
        title: String::new(),
        game_id: Some(draft.game_id.to_string()),
        appid: draft.appid,
        install_dir: Some(draft.install_dir.to_string_lossy().into_owned()),
        exe_path: draft.exe_path.clone(),
        area: settings.area.clone(),
        width: settings.width,
        height: settings.height,
        topmost: settings.topmost,
        remove_menu: settings.remove_menu,
        strip_extra_styles: settings.strip_extra_styles,
        hide_taskbar: settings.hide_taskbar,
        hide_cursor: settings.hide_cursor,
        mute_background: settings.mute_background,
        enabled: true,
    };
    favorite.normalize();
    favorites.push(favorite);
}

/// The game's own executable: the recorded path when it still exists,
/// otherwise the best candidate found in the install folder.
pub(crate) fn resolve_game_executable(
    install_dir: &Path,
    recorded: Option<&str>,
) -> Option<PathBuf> {
    if let Some(recorded) = recorded {
        let path = Path::new(recorded);
        if path.is_file() {
            return Some(path.to_path_buf());
        }
    }
    let mut executables = Vec::new();
    collect_executables(install_dir, &mut executables, 0);
    executables
        .into_iter()
        .filter(|path| !is_helper_executable(path))
        .max_by_key(|path| {
            (
                is_shipping_executable(path),
                path.metadata().map(|metadata| metadata.len()).unwrap_or(0),
            )
        })
}

fn collect_executables(dir: &Path, found: &mut Vec<PathBuf>, depth: u32) {
    const MAX_DEPTH: u32 = 6;
    const MAX_EXECUTABLES: usize = 400;
    if depth > MAX_DEPTH || found.len() >= MAX_EXECUTABLES {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_executables(&path, found, depth + 1);
        } else if path
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("exe"))
        {
            found.push(path);
        }
    }
}

fn is_shipping_executable(path: &Path) -> bool {
    path.file_name().is_some_and(|name| {
        name.to_string_lossy()
            .to_ascii_lowercase()
            .ends_with("shipping.exe")
    })
}

fn is_helper_executable(path: &Path) -> bool {
    path.file_name()
        .is_some_and(|name| is_helper_process_name(&name.to_string_lossy()))
}

/// Process names that belong to launchers, installers, or crash handlers.
fn is_helper_process_name(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    name.contains("crashreport")
        || name.contains("crashpad")
        || name.contains("werfault")
        || name.contains("unitycrashhandler")
        || name.contains("launcher")
        || name.contains("unins")
        || name.contains("dxsetup")
        || name.contains("vcredist")
        || name.contains("easyanticheat")
        || name.contains("battleye")
        || name.contains("cefsubprocess")
}

fn is_steam_window(window: &WindowInfo) -> bool {
    matches!(
        window.process.to_ascii_lowercase().as_str(),
        "steam.exe" | "steamwebhelper.exe" | "gameoverlayui.exe"
    )
}

/// Windows that belong to a launcher, updater, or crash handler rather than to
/// the running game. They are shown in the manual list but never auto-picked.
fn is_helper_window(window: &WindowInfo) -> bool {
    is_helper_process_name(&window.process)
        || window.title.to_ascii_lowercase().contains("crash reporter")
}

/// Pick the window most likely to be the launched game.
///
/// Titles often carry a build/version suffix (for example
/// `Icarus-3.0.39.161024-Shipping-DangerousHorizons`), so the game name is
/// matched as a substring rather than as the whole title. The game's own binary
/// and the largest window win; a window that already matches the profile wins
/// outright.
fn pick_game_window<'a>(
    candidates: &'a [WindowInfo],
    game_name: &str,
    profile: Option<&Favorite>,
) -> Option<&'a WindowInfo> {
    candidates
        .iter()
        .filter(|window| !is_helper_window(window))
        .max_by_key(|window| detection_score(window, game_name, profile))
}

fn detection_score(window: &WindowInfo, game_name: &str, profile: Option<&Favorite>) -> i64 {
    let mut score = i64::from(window.rect.w) * i64::from(window.rect.h) / 1000;
    let process = window.process.to_ascii_lowercase();
    let name = game_name.trim().to_ascii_lowercase();
    if process.ends_with("shipping.exe") {
        score += 1_000_000;
    }
    if !name.is_empty() && window.title.to_ascii_lowercase().contains(&name) {
        score += 10_000_000;
    }
    if profile.is_some_and(|profile| {
        !profile.process.trim().is_empty()
            && profile.matches(&window.title, &window.process, window.exe_path.as_deref())
    }) {
        score += 100_000_000;
    }
    score
}

#[cfg(test)]
mod tests {
    use super::{
        detection_score, pick_game_window, resolve_game_executable, update_profile_for_window,
        window_is_applied, PendingLaunch,
    };
    use crate::config::{Favorite, WindowArea, WindowSettings};
    use crate::geometry::Rect;
    use crate::win::WindowInfo;
    use std::collections::HashSet;
    use std::path::PathBuf;
    use std::time::Instant;

    fn window(title: &str, process: &str, width: i32, height: i32) -> WindowInfo {
        WindowInfo {
            hwnd: std::ptr::null_mut(),
            title: title.into(),
            process: process.into(),
            exe_path: Some(format!(r"D:\SteamLibrary\steamapps\common\Game\{process}")),
            pid: 1,
            rect: Rect::new(0, 0, width, height),
            monitor: Rect::new(0, 0, 2560, 1440),
            topmost: false,
            borderless: false,
            minimized: false,
        }
    }

    fn pending(profile_index: Option<usize>) -> PendingLaunch {
        PendingLaunch {
            game_id: "steam:1149460".into(),
            appid: Some(1_149_460),
            game_name: "Icarus".into(),
            install_dir: PathBuf::from(r"D:\SteamLibrary\steamapps\common\Icarus"),
            expected_process: String::new(),
            profile_index,
            settings: WindowSettings {
                area: Some(WindowArea {
                    monitor: 0,
                    device: r"\\.\DISPLAY1".into(),
                    x: 1280,
                    y: 0,
                    width: 0,
                    height: 0,
                }),
                topmost: true,
                ..WindowSettings::default()
            },
            baseline: HashSet::new(),
            candidates: Vec::new(),
            started: Instant::now(),
            last_poll: Instant::now(),
            phase: super::LaunchPhase::Waiting,
            detected: None,
            best_key: None,
            best_since: Instant::now(),
        }
    }

    #[test]
    fn prefers_the_game_window_over_a_launcher() {
        let candidates = vec![
            window("Icarus Launcher", "IcarusLauncher.exe", 900, 600),
            window("Icarus", "Icarus.exe", 1280, 720),
            window(
                "Icarus-3.0.39.161024-Shipping-DangerousHorizons",
                "Icarus-Win64-Shipping.exe",
                2560,
                1440,
            ),
        ];
        let picked = pick_game_window(&candidates, "Icarus", None).expect("a window");
        assert_eq!(picked.process, "Icarus-Win64-Shipping.exe");
    }

    #[test]
    fn version_suffix_still_matches_the_game_name() {
        let candidates = vec![
            window("Untitled Window", "Other.exe", 2560, 1440),
            window("Demonologist-1.4.2-Shipping", "Demonologist.exe", 1280, 720),
        ];
        let picked = pick_game_window(&candidates, "Demonologist", None).expect("a window");
        assert_eq!(picked.process, "Demonologist.exe");
    }

    #[test]
    fn never_auto_picks_a_crash_reporter() {
        let candidates = vec![window(
            "Icarus Crash Reporter",
            "CrashReportClient.exe",
            800,
            600,
        )];
        assert!(pick_game_window(&candidates, "Icarus", None).is_none());
    }

    #[test]
    fn a_matching_profile_wins_over_window_size() {
        let favorite = Favorite {
            name: "Game".into(),
            process: "Game.exe".into(),
            ..Favorite::default()
        };
        let candidates = vec![
            window("Game", "Overlay.exe", 2560, 1440),
            window("Game", "Game.exe", 1280, 720),
        ];
        let picked = pick_game_window(&candidates, "Game", Some(&favorite)).expect("a window");
        assert_eq!(picked.process, "Game.exe");
        let scores: Vec<i64> = candidates
            .iter()
            .map(|window| detection_score(window, "Game", Some(&favorite)))
            .collect();
        assert!(scores[1] > scores[0]);
    }

    #[test]
    fn detection_writes_process_and_exe_to_the_existing_profile() {
        let mut favorites = vec![Favorite {
            name: "Icarus".into(),
            game_id: Some("steam:1149460".into()),
            appid: Some(1_149_460),
            install_dir: Some(r"D:\SteamLibrary\steamapps\common\Icarus".into()),
            ..Favorite::default()
        }];
        let window = window(
            "Icarus-3.0.39.161024-Shipping-DangerousHorizons",
            "Icarus-Win64-Shipping.exe",
            2560,
            1440,
        );
        update_profile_for_window(&pending(Some(0)), &window, &mut favorites);
        assert_eq!(favorites.len(), 1);
        assert_eq!(favorites[0].name, "Icarus");
        assert_eq!(favorites[0].process, "Icarus-Win64-Shipping.exe");
        assert_eq!(
            favorites[0].exe_path.as_deref(),
            Some(r"D:\SteamLibrary\steamapps\common\Game\Icarus-Win64-Shipping.exe")
        );
        assert!(favorites[0].topmost);
        assert!(favorites[0].enabled);
        assert!(favorites[0].matches(
            "Icarus-3.0.39.161024-Shipping-DangerousHorizons",
            "Icarus-Win64-Shipping.exe",
            Some(r"D:\SteamLibrary\steamapps\common\Game\Icarus-Win64-Shipping.exe"),
        ));
    }

    #[test]
    fn detection_creates_a_profile_when_the_game_has_none() {
        let mut favorites = Vec::new();
        let window = window("Icarus", "Icarus-Win64-Shipping.exe", 2560, 1440);
        update_profile_for_window(&pending(None), &window, &mut favorites);
        assert_eq!(favorites.len(), 1);
        assert_eq!(favorites[0].name, "Icarus");
        assert_eq!(favorites[0].process, "Icarus-Win64-Shipping.exe");
        assert_eq!(favorites[0].game_id.as_deref(), Some("steam:1149460"));
        assert_eq!(
            favorites[0].install_dir.as_deref(),
            Some(r"D:\SteamLibrary\steamapps\common\Icarus")
        );
        assert!(favorites[0].enabled);
    }

    fn scratch_dir(name: &str) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join(format!("{name}-{}", std::process::id()))
    }

    #[test]
    fn resolves_the_game_executable_from_the_install_folder() {
        let root = scratch_dir("borderless-exe-test");
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("Binaries").join("Win64")).expect("create tree");
        std::fs::write(root.join("Game.exe"), b"shim").expect("write");
        std::fs::write(
            root.join("Binaries")
                .join("Win64")
                .join("Game-Win64-Shipping.exe"),
            b"game-binary",
        )
        .expect("write");
        std::fs::write(root.join("CrashReportClient.exe"), b"crash").expect("write");

        let resolved = resolve_game_executable(&root, None).expect("an executable");
        assert!(resolved.ends_with("Game-Win64-Shipping.exe"));

        // A recorded path that still exists wins over the scan.
        let recorded = root.join("Game.exe");
        assert_eq!(
            resolve_game_executable(&root, Some(recorded.to_str().expect("utf8"))).as_deref(),
            Some(recorded.as_path())
        );

        // A recorded path that disappeared falls back to the scan.
        let missing = root.join("Moved.exe");
        let resolved = resolve_game_executable(&root, Some(missing.to_str().expect("utf8")))
            .expect("an executable");
        assert!(resolved.ends_with("Game-Win64-Shipping.exe"));

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn resolve_ignores_helpers_and_empty_folders() {
        let root = scratch_dir("borderless-exe-helpers");
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("create tree");
        std::fs::write(root.join("CrashReportClient.exe"), b"crash").expect("write");
        std::fs::write(root.join("Uninstall.exe"), b"unins").expect("write");
        assert!(resolve_game_executable(&root, None).is_none());
        assert!(resolve_game_executable(&root.join("missing"), None).is_none());
        let _ = std::fs::remove_dir_all(&root);
    }

    fn phasmophobia_settings() -> WindowSettings {
        WindowSettings {
            area: Some(WindowArea {
                monitor: 0,
                device: String::new(),
                x: 0,
                y: 0,
                width: 2560,
                height: 1440,
            }),
            topmost: true,
            ..WindowSettings::default()
        }
    }

    #[test]
    fn a_window_the_game_reset_is_not_applied_any_more() {
        let settings = phasmophobia_settings();
        let target = Rect::new(0, 0, 2560, 1440);

        // What the window looks like right after Apply.
        let mut window = window("Phasmophobia", "Phasmophobia.exe", 2560, 1440);
        window.borderless = true;
        window.topmost = true;
        assert!(window_is_applied(&window, &settings, target));

        // Phasmophobia goes back to its saved 1920x1080 windowed state.
        window.borderless = false;
        window.topmost = false;
        window.rect = Rect::new(1599, 160, 1920, 1080);
        assert!(!window_is_applied(&window, &settings, target));
    }

    #[test]
    fn losing_the_pin_or_the_area_is_detected() {
        let settings = phasmophobia_settings();
        let target = Rect::new(0, 0, 2560, 1440);
        let mut window = window("Phasmophobia", "Phasmophobia.exe", 2560, 1440);
        window.borderless = true;
        window.topmost = true;
        assert!(window_is_applied(&window, &settings, target));

        // Frame gone but not topmost: still needs re-applying.
        window.topmost = false;
        assert!(!window_is_applied(&window, &settings, target));

        // Topmost back but the window is somewhere else.
        window.topmost = true;
        window.rect = Rect::new(1280, 0, 2560, 1400);
        assert!(!window_is_applied(&window, &settings, target));
    }
}
