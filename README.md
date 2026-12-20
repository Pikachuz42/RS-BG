# RustBorderless

A modern, native borderless-window tool for Windows, written in Rust.

![RustBorderless](screenshot.png)

RustBorderless removes a game's window frame, places it in a chosen monitor area,
and can keep it above the taskbar. It reads installed **Steam** and **Riot**
games, shows their local cover art, can launch a game and apply its profile when
the game window appears, and falls back to a normal running-window picker for
everything else.

## Features

- **Game Library** page with installed Steam, Riot, and manual game entries.
- **Local game icons**: Steam library covers, Riot product icons, and optional custom icons.
- **Launch & apply** through Steam, Riot Client, or a manual executable, with automatic profile reuse; the game window is detected and saved to the profile automatically.
- **Visual area editor** with eight resize handles, edge snapping, presets, and a 16:9 lock.
- **Start with Windows**, **start hidden in the tray**, and **close-to-tray** options.
- Tray icon with Show, Hide to tray, and Exit; a **Hide** button in the header.
- Profiles can match by executable path, process name, title substring, or a combination.
- Automatic re-apply whenever a managed game resets its window (for example Phasmophobia when a lobby or level loads).
- Live list of visible, ownerless top-level windows with process and size.
- Apply borderless mode with optional topmost, menu removal, and extended-style cleanup.
- Hide the Windows taskbar and/or the system cursor; both restore automatically.
- Mute a game while it is in the background, using the Windows audio session mixer.
- Restore the original style, position, and size.
- Persistent diagnostic log with **Open log** and **Copy diagnostics**.
- Global hotkeys, adjustable in Settings (`Ctrl+Alt+B` / `Ctrl+Alt+R` by default).
- Dark and light themes.
- DPI-aware (per-monitor v2), so 125%/150% scaling does not give wrong sizes.
- Single-instance behavior that restores and focuses the existing window.
- Custom app/installer icon and a hidden-console release build.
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
2. Select an installed Steam/Riot game, or press **Add** for a manual entry.
3. Choose its monitor and drag/resize its area in the preview, or use a preset.
4. Press **Launch & apply**.

Riot games with a known game process are configured automatically on launch.
For Steam games, RustBorderless watches the windows that appear after the click,
ignores launchers and crash reporters, applies the area to the game window it
detects, and saves that window's process and executable to the profile. Titles
with a build suffix (`Icarus-3.0.39.161024-Shipping-...`) are recognised by the
game name. If detection cannot decide, the candidate list is shown so you can
pick the window yourself; that pick is saved too.

The **Game profile** card shows what the saved profile matches and flags a
recorded executable that no longer exists. **Re-detect exe** — or **Apply to
running game** when the game is already open — re-reads the executable and
writes its process name and path into the profile, so the profile keeps matching
after a game update moved or renamed its executable. When the game is running
its window is used and the area is applied; otherwise the executable is resolved
from the install folder (the saved path when it still exists, else a
`*Shipping.exe` or the largest non-launcher executable).

For Epic, GOG, Xbox, or standalone games, use **Add** and enter the executable,
optional arguments, install folder, and optional icon path. Manual entries are
stored in `[[manual_games]]` and use the same profiles and area editor.

The area is a **window rectangle**, not the game's render resolution. A game that
renders 16:9 into a 21:9 window may still stretch or letterbox.

### Tray and startup

Use **Hide** in the header, or the tray menu, to keep RustBorderless running without
a window. Left-click the tray icon to restore it. With **Close button hides to
tray** enabled (the default), the window X button hides the app instead of
quitting; use tray **Exit** to quit.

The tray menu also has **Restore all windows**, which restores every window
managed in the current session.

In **Settings**, enable **Start with Windows** to add RustBorderless to the current
user's Run key. Enable **Start hidden in tray** to launch it with `--minimized`,
so it appears only in the tray at sign-in. The startup entry points at the
executable that is currently running.

Launching `borderless.exe` again restores and focuses the running instance. It
does not create a second process.

### Running windows

1. Start the game in windowed mode.
2. Open the **Windows** tab and select it.
3. Choose its area.
4. Press **Apply borderless**.
5. Use **Restore** to return to the original style and position.

**Restore all** restores every window managed in the session. **Restore &
disable profile** restores the selected window and disables the profile that
matches it, so it will not auto-apply again. To stop all auto-application
temporarily, disable **Auto-apply matching profiles** in Settings.

`Always on top` uses `HWND_TOPMOST`, so a full-monitor window covers the taskbar.
`Remove menus` is permanent for that window session; the restore dialog warns
about it. `Strip extra window styles` removes 3D edges, tool-window bits,
layering, and similar extended styles. Turn it off if a particular game
misbehaves.

`Hide taskbar` and `Hide cursor` are system-wide effects. They are restored when
the window is restored or RustBorderless exits. A crash-recovery marker also
restores a taskbar left hidden by an interrupted session. `Mute in background`
mutes the game's audio session whenever it is not the foreground window.

### Riot compatibility

| Game | Target process | Recommended in-game mode |
|---|---|---|
| VALORANT | `VALORANT-Win64-Shipping.exe` | Windowed Fullscreen or Windowed |
| League of Legends | `League of Legends.exe` | Borderless or Windowed |
| Teamfight Tactics | `TFTClient-Win64-Shipping.exe` | Borderless or Windowed |

VALORANT uses Vanguard and may force exclusive fullscreen. RustBorderless can only
change the Windows window; it cannot override a game that owns the display
exclusively. Set the in-game display mode first, then apply the profile. The
League profile intentionally targets the in-game process, not `LeagueClient.exe`.

## Hotkeys

| Shortcut | Action |
|---|---|
| `Ctrl+Alt+B` | Toggle borderless on the foreground window |
| `Ctrl+Alt+R` | Restore the foreground window |

Change them in **Settings → Hotkeys**, then press **Apply hotkeys**. Use
combinations such as `Ctrl+Shift+B`, `Alt+F10`, or `Win+Alt+R`.

## Configuration

On first launch, RustBorderless writes the template in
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
exe_path = 'D:\SteamLibrary\steamapps\common\Example\example.exe'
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
library entry. `exe_path` is optional and makes matching exact when two games
share a process name. A profile with `exe_path`, `process`, and `title` all empty
matches every window started from its `install_dir`; this is how a Steam profile
works before its window has been seen. Without an `install_dir` such a profile
never auto-matches, but it can still be launched from the Library page.

Manual library entries:

```toml
[[manual_games]]
name = "Example Game"
executable = 'C:\Games\Example\Example.exe'
args = ""
install_dir = 'C:\Games\Example'
icon = ""
```

Startup and tray settings live under `[general]`:

```toml
start_with_windows = false
start_minimized = false
close_to_tray = true
```

Set `BORDERLESS_CONFIG` to use a different file, for example for a portable setup.

## Diagnostics

RustBorderless writes a rotating log to:

```text
%APPDATA%\Borderless\borderless.log
```

Use **Settings → Diagnostics → Open log** or **Copy diagnostics** when reporting
a launch, tray, or window-placement problem. The log is local and is not uploaded.

## Troubleshooting

- **"Windows refused the style change"** — Windows blocks a lower-integrity
  process from changing a higher-integrity window. Run RustBorderless at the same
  elevation as the game (both normal, or both elevated).
- **A hotkey does not work** — another application may own that combination.
  Pick another one under **Settings → Hotkeys** and press **Apply hotkeys**.
- **A game still has a thin border** — leave **Strip extra window styles**
  enabled. If the game misbehaves with it, disable it and try again.
- **Menus disappeared** — menu removal is permanent for the current window
  session; use it only when you do not need the game's menu bar.
- **Steam library is empty** — RustBorderless reads local Steam manifests. Start
  Steam once, install a game, then press **Refresh**. It does not use the Steam
  Web API.
- **Launch & apply picks a launcher** — use the window picker and select the real
  game window. The profile is updated to that process.
- **Riot library is empty** — start Riot Client once and make sure the game is
  installed under `C:\Riot Games`. RustBorderless reads the local Riot metadata and
  does not use the Riot API.
- **VALORANT does not keep the area** — Vanguard and exclusive fullscreen can
  override external window changes. Set VALORANT to **Windowed Fullscreen** or
  **Windowed** in-game first.
- **Tray icon seems missing** — Windows may hide new tray icons in the overflow
  panel. Open the tray overflow and pin RustBorderless.
- **The X button does not exit** — **Close button hides to tray** is enabled by
  default. Use tray **Exit**, or disable the setting.
- **The game ignores the area** — some games reset their window later (for
  example when a lobby or level loads). While a window is managed RustBorderless
  keeps watching it and re-applies the area automatically; **Restore** stops the
  watch. Minimized windows are left alone until they come back. If the game
  forces exclusive fullscreen, use its own borderless/fullscreen mode. Window
  geometry cannot change the internal render resolution.
- **I want to stop a profile from applying** — use **Restore & disable
  profile** in the Windows tab, or disable the profile under Profiles. Restore
  alone prevents re-application for that window in the current session, but a
  restart creates a new window and the profile can apply again unless disabled.

## Packaging

Build the portable ZIP and installer with:

```powershell
.\release.ps1
```

This runs the release build, creates `dist\RustBorderless-0.4.3-win64.zip`, compiles
[`installer.iss`](installer.iss) with Inno Setup 6, and optionally signs the
artifacts. The setup executable is written to
`dist\RustBorderless-0.4.3-setup.exe`. A `dist\SHA256SUMS.txt` file is generated
for verifying the downloaded artifacts.

If script execution is blocked by policy:

```powershell
powershell -ExecutionPolicy Bypass -File .\release.ps1
```

### Code signing

Signing requires an Authenticode PFX certificate. Set:

```powershell
$env:BORDERLESS_SIGN_CERT = "C:\path\to\certificate.pfx"
$env:BORDERLESS_SIGN_PASSWORD = "..."
.\release.ps1
```

The script signs the executable before packaging and the installer afterward, so
the ZIP and installer both contain a signed binary. Without a certificate the
build is unsigned and Windows SmartScreen may warn. Signing is intentionally not
checked into the repository.

## CI

GitHub Actions runs formatting, tests, clippy, release build, portable packaging,
and Inno Setup compilation on Windows. Unsigned installer/ZIP artifacts are
uploaded from each green run. The workflow is
[`.github/workflows/ci.yml`](.github/workflows/ci.yml).

## Project layout

| File | Responsibility |
|---|---|
| `src/main.rs` | Entry point, DPI awareness, single-instance handoff, eframe setup |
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
| `src/config.rs` | TOML config, defaults, validation, profiles, manual games |
| `src/geometry.rs` | Rectangle math and centering tests |
| `assets/icon.ico` | App, tray, and installer icon |
| `sign.ps1` | Optional Authenticode signing |
| `release.ps1` | Build, package, installer, signing |
| `.github/workflows/ci.yml` | Windows CI and artifacts |

## Contributing and security

See [CONTRIBUTING.md](CONTRIBUTING.md) for build/test and PR expectations.
Report security issues privately through the repository's **Security** tab; see
[SECURITY.md](SECURITY.md).

## Compatibility and risk

RustBorderless changes window styles and positions for games and applications.
Some games, launchers, or anti-cheat systems may reject, reset, or flag external
window changes. Use it at your own risk and follow each game's terms of service.
The software is provided without warranty under the GPL.

## License

GPL-2.0-or-later. See [LICENSE](LICENSE).

RustBorderless is inspired by the original
[Borderless Gaming](https://github.com/Codeusa/Borderless-Gaming) by AndrewMD5.
This is an independent Rust implementation; no C# source was copied.

RustBorderless is not affiliated with, endorsed by, or sponsored by Borderless
Gaming or its author.
