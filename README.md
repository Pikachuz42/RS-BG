# Borderless

A modern, native Windows Borderless Gaming replacement, written in Rust.

![Borderless](screenshot.png)

Borderless removes a game's window frame, places it in a chosen monitor area,
and can keep it above the taskbar. It reads installed **Steam** and **Riot**
games, shows their local cover art, can launch a game and apply its profile when
the game window appears, and falls back to a normal running-window picker for
everything else.

## Features

- **Game Library** page with installed Steam and Riot games, sizes, and search.
- **Local game icons**: Steam library covers and Riot's own product icons.
- **Launch & apply** through Steam or Riot Client, with automatic profile reuse.
- **Visual area editor**: monitor selection, drag-to-move rectangle, presets, and numeric X/Y/W/H.
- **Start with Windows** and **start hidden in the tray** options.
- Tray icon with Show, Hide to tray, and Exit; a **Hide to tray** button in the header.
- Live list of visible, ownerless top-level windows with process and size.
- Search by window title or executable name.
- Apply borderless mode with optional topmost, menu removal, and extended-style cleanup.
- Hide the Windows taskbar and/or the system cursor; both restore automatically.
- Mute a game while it is in the background, using the Windows audio session mixer.
- Restore the original style, position, and size.
- Profiles with process/title matching, auto-apply, enable/disable, and edit.
- Global hotkeys, adjustable in Settings (`Ctrl+Alt+B` / `Ctrl+Alt+R` by default).
- Dark and light themes.
- DPI-aware (per-monitor v2), so 125%/150% scaling does not give wrong sizes.
- Single-instance behavior: launching again activates the existing window.
- Custom app icon and a hidden-console release build.
- Config is plain TOML at `%APPDATA%\Borderless\config.toml`, created from a commented template.
- `BORDERLESS_CONFIG` can point at a different config path.
- Steam/Riot discovery is local and read-only. No API key, account, or network request is needed.

## Build

Requirements: Windows, Rust 1.95+, and a working linker (MSVC or GNU toolchain).

```powershell
cargo build --release
```

The executable is `target\release\borderless.exe`.

```powershell
cargo run --release
```

For development:

```powershell
cargo test
cargo clippy --all-targets -- -D warnings
```

Five ignored tests exercise the real taskbar, the system cursor, Steam/Riot
discovery, and Steam cover lookup. Run them serially only when you are ready for
the taskbar to disappear briefly:

```powershell
cargo test -- --ignored --test-threads=1
```

## Usage

### Game library

1. Open the **Library** tab.
2. Select an installed Steam or Riot game.
3. Choose its monitor and drag its area in the preview, or use a preset.
4. Press **Launch & apply**.

Riot games with a known game process are configured automatically on launch.
For Steam games, the first launch asks which new window belongs to the game and
saves that choice as a profile. On later launches Borderless applies the profile
automatically. If a launcher appears first, pick the actual game window; the
profile is updated.

The area is a **window rectangle**, not the game's render resolution. A game that
renders 16:9 into a 21:9 window may still stretch or letterbox.

### Tray and startup

Use **Hide to tray** in the header, or the tray menu, to keep Borderless running
without a window. Left-click the tray icon to restore it.

In **Settings**, enable **Start with Windows** to add Borderless to the current
user's Run key. Enable **Start hidden in tray** to launch it with `--minimized`,
so it appears only in the tray at sign-in. The startup entry points at the
executable that is currently running.

### Running windows

1. Start the game in windowed mode.
2. Open the **Windows** tab and select it.
3. Choose its area.
4. Press **Apply borderless**.
5. Use **Restore** to return to the original style and position.

`Always on top` uses `HWND_TOPMOST`, so a full-monitor window covers the taskbar.
`Remove menus` is permanent for that window session; the restore dialog warns
about it. `Strip extra window styles` removes 3D edges, tool-window bits,
layering, and similar extended styles. Turn it off if a particular game
misbehaves.

`Hide taskbar` and `Hide cursor` are system-wide effects. They are restored when
the window is restored or Borderless exits. A crash-recovery marker also
restores a taskbar left hidden by an interrupted session. `Mute in background`
mutes the game's audio session whenever it is not the foreground window.

## Hotkeys

| Shortcut | Action |
|---|---|
| `Ctrl+Alt+B` | Toggle borderless on the foreground window |
| `Ctrl+Alt+R` | Restore the foreground window |

Change them in **Settings → Hotkeys**, then press **Apply hotkeys**. Use
combinations such as `Ctrl+Shift+B`, `Alt+F10`, or `Win+Alt+R`.

## Configuration

On first launch, Borderless writes the template in
[`config.example.toml`](config.example.toml) to:

```text
%APPDATA%\Borderless\config.toml
```

The file contains general settings, default layout, hotkeys, and profiles.
Profiles are stored under the legacy `[[favorites]]` TOML key for compatibility:

```toml
[[favorites]]
name = "Example Game"
process = "example.exe"
title = ""
game_id = "steam:123456"
appid = 123456
install_dir = 'D:\SteamLibrary\steamapps\common\Example'
width = 0
height = 0
topmost = false
remove_menu = false
strip_extra_styles = true
hide_taskbar = false
hide_cursor = false
mute_background = false
enabled = true

[favorites.area]
monitor = 0
device = '\\.\DISPLAY1'
x = 1280
y = 0
width = 2560
height = 1440
```

The area is monitor-local physical pixels. `width`/`height` of `0` means "fill
the selected monitor"; `x`/`y` are ignored in that case. The `device` field keeps
the profile attached to the right display if monitor order changes. The
`width`/`height` fields at the top level are retained for older configs.

`game_id` is `steam:<appid>` or `riot:<product>`; it links a profile to a
library entry. A profile with both `process` and `title` empty never
auto-matches, but it can still be launched from the Library page.

Startup settings live under `[general]`:

```toml
start_with_windows = false
start_minimized = false
```

Set `BORDERLESS_CONFIG` to use a different file, for example for a portable setup.

## Troubleshooting

- **"Windows refused the style change"** — Windows blocks a lower-integrity
  process from changing a higher-integrity window. Run Borderless at the same
  elevation as the game (both normal, or both elevated).
- **A hotkey does not work** — another application may own that combination.
  Pick another one under **Settings → Hotkeys** and press **Apply hotkeys**.
- **A game still has a thin border** — leave **Strip extra window styles**
  enabled. If the game misbehaves with it, disable it and try again.
- **Menus disappeared** — menu removal is permanent for the current window
  session; use it only when you do not need the game's menu bar.
- **Steam library is empty** — Borderless reads local Steam manifests. Start
  Steam once, install a game, then press **Refresh**. It does not use the Steam
  Web API.
- **Launch & apply picks a launcher** — use the window picker and select the real
  game window. The profile is updated to that process.
- **Riot library is empty** — start Riot Client once and make sure the game is
  installed under `C:\Riot Games`. Borderless reads the local Riot metadata and
  does not use the Riot API.
- **VALORANT does not keep the area** — Vanguard and exclusive fullscreen can
  override external window changes. Set VALORANT to **Windowed Fullscreen** or
  **Windowed** in-game first.
- **Tray icon seems missing** — Windows may hide new tray icons in the overflow
  panel. Open the tray overflow and pin Borderless.
- **The game ignores the area** — some games reset their window after startup.
  Try applying again, or use the game's own borderless/fullscreen mode. Window
  geometry cannot change the internal render resolution.

## Packaging

Create a portable folder and zip:

```powershell
.\package.ps1
```

The output is `dist\Borderless-0.3.0-win64.zip`.

If script execution is blocked by policy:

```powershell
powershell -ExecutionPolicy Bypass -File .\package.ps1
```

If [Inno Setup 6](https://jrsoftware.org/isinfo.php) is installed, compile the
installer script:

```powershell
iscc installer.iss
```

The setup executable is written to `dist\Borderless-0.3.0-setup.exe`.

## Project layout

| File | Responsibility |
|---|---|
| `src/main.rs` | Entry point, DPI awareness, icon, single instance, eframe setup |
| `src/app.rs` | App state, actions, auto-apply, hotkey events, system effects |
| `src/ui.rs` | egui theme and the full interface |
| `src/win.rs` | Win32 enumeration, style changes, restore, process info |
| `src/effects.rs` | Taskbar/cursor hiding and crash recovery |
| `src/audio.rs` | Windows audio-session mute |
| `src/library.rs` | Unified game model and Steam cover lookup |
| `src/steam.rs` | Local Steam library discovery and launch protocol |
| `src/riot.rs` | Riot metadata discovery and Riot Client launch |
| `src/startup.rs` | Windows Run-key registration |
| `src/tray.rs` | Win32 tray icon, menu, and events |
| `src/hotkeys.rs` | Global hotkey registration and message loop |
| `src/config.rs` | TOML config, defaults, validation, profiles |
| `src/geometry.rs` | Rectangle math and centering tests |

## License

GPL-2.0-or-later. See [LICENSE](LICENSE).

Borderless is inspired by the original
[Borderless Gaming](https://github.com/Codeusa/Borderless-Gaming) by AndrewMD5.
This is an independent Rust implementation; no C# source was copied.
