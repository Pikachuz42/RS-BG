# Contributing to RustBorderless

Thanks for helping improve RustBorderless.

## Requirements

- Windows 10 or 11, x64
- Rust 1.95 or newer
- A working MSVC or GNU linker
- Optional: Inno Setup 6 for installer builds

## Build and test

```powershell
cargo fmt --check
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release
```

The environment-dependent tests are ignored by default because they alter the
real taskbar/cursor and require local Steam/Riot installations:

```powershell
cargo test -- --ignored --test-threads=1
```

Please do not run those while recording a game or sharing your desktop.

## Running

```powershell
cargo run --release
```

The app writes its config to `%APPDATA%\Borderless\config.toml` for compatibility
with earlier releases. Do not commit that file or the generated log.

## Pull requests

- Keep changes focused and explain the user-visible behavior.
- Add or update tests for logic that can be tested without a live game.
- Run formatting, tests, and clippy before opening the PR.
- Do not include tokens, personal paths, account names, or game-cover artwork in
  screenshots or fixtures.
- Update the README when behavior or configuration changes.
- UI changes should include a sanitized screenshot when useful.

## Windows-specific behavior

Window style changes, DPI coordinates, tray handling, and startup entries are
sensitive to integrity levels and multiple monitors. When reporting a bug,
include:

- Windows version
- RustBorderless version
- monitor layout and scaling
- whether the game/launcher is elevated
- relevant log lines with personal paths redacted

## License

By contributing, you agree that your contribution is licensed under
GPL-2.0-or-later, matching the project.
