# OniAnvil Workspace Rules

## Local Build & Test Environment (Windows / WinLibs GNU)

- Native builds and tests on Windows must use the GNU toolchain (`+stable-x86_64-pc-windows-gnu`), not MSVC (`link.exe` is not installed).
- WinLibs `mingw64\bin` path:
  `$env:LOCALAPPDATA\Microsoft\WinGet\Packages\BrechtSanders.WinLibs.POSIX.UCRT_Microsoft.Winget.Source_8wekyb3d8bbwe\mingw64\bin`
- Before running native Cargo commands in PowerShell, prepend both WinLibs `mingw64\bin` and `$env:USERPROFILE\.cargo\bin` to `$env:PATH`:
  ```powershell
  $env:PATH = "$env:LOCALAPPDATA\Microsoft\WinGet\Packages\BrechtSanders.WinLibs.POSIX.UCRT_Microsoft.Winget.Source_8wekyb3d8bbwe\mingw64\bin;$env:USERPROFILE\.cargo\bin;$env:PATH"
  ```
- If the WinLibs folder name changes after a WinGet upgrade, locate `gcc.exe` via:
  ```powershell
  Get-ChildItem "$env:LOCALAPPDATA\Microsoft\WinGet" -Recurse -Filter gcc.exe
  ```
  and use its parent directory.

## Mandatory Pre-Commit Checks

Before every `git commit` or `git push` involving code changes, run all three checks locally and verify exit code `0`:

1. `cargo +stable-x86_64-pc-windows-gnu test` (all native tests pass, 0 failed)
2. `cargo +stable-x86_64-pc-windows-gnu clippy --all-targets -- -D warnings` (0 warnings)
3. `cargo clippy --target wasm32-unknown-unknown --all-targets -- -D warnings` (0 warnings)

Never commit or push code changes without passing local native `cargo test` and Clippy checks first.

## Always-On Engineering Workflow (`ub-mode`)

- Whenever writing or changing code, always read and follow `.agents/skills/ub-mode/SKILL.md` automatically (**First Make it Work** → **Then Make it Right** → **Follow Practice**), without waiting for the user to invoke `/ub-mode`.
- `.agents/skills/ub-mode/SKILL.md` is the single source of truth for the detailed rules; any `Commit and Push` step must still pass all **Mandatory Pre-Commit Checks** above first, and never bump versions or cut release tags without explicit user confirmation.

## Project Architecture & Context

- Read `PROJECT_CONTEXT.md` as the architectural and roadmap source of truth (v1.5.0 released, 259 native tests; 18 tools, 16 layer blend modes, clipping masks, layer groups, per-frame cel opacity, binary `.aseprite` import/export, WebM video export, Cloth Physics FX, 2.5D Light & Texture, Physics Particles, Styled Pixel Text, Tilemap Studio, 37 locales, 35 themes, built-in desktop MCP server with 40 tools & PNG vision; Phase 1 + Phase 2 + Phase 3 complete).

## Localization Rules (`assets/locales/*.json`)

- All 37 locale JSON files must maintain 100% key parity (verified by `test_locale_dictionaries_key_parity`) and zero missing `i18n.tr(...)` keys across `src/`.
- Always provide genuine native translations for all 36 non-English locales (no English fallback strings).
- Simplified and Traditional Chinese files are lowercase: `assets/locales/zh-cn.json` and `assets/locales/zh-tw.json`.

## UI, `egui 0.37` & Repo Conventions

- **Top menu bar (`src/ui/top_bar.rs`):** Menus are `File`, `Edit` (includes Canvas Size / Re-Grid / Auto-Crop), `Select`, `Filters`, `Pen` (marked Experimental inside), `Generate`, `View`, `Language`, `Help`. Use `show_fitted_menu`, `show_fitted_submenu` (with `ui.scope_id()`, not deprecated `ui.id()`), `menu_action`, `menu_checkbox_row`, and `menu_radio_row` so every menu keeps uniform icon alignment, theme-contrasted checkmarks, and compact popup width.
- **Left dock (`src/ui/left_dock.rs`):** Tool buttons are icons-only (`34×28`) with full hover tooltips; pen/stylus/stabilizer/preset settings belong in the `Pen` top menu, not the contextual toolbar.
- **Hotkeys (`src/io/settings.rs`, `src/app.rs`, `src/ui/modals.rs`):** Ignore standalone modifier keys via `is_modifier_key` when recording shortcuts, enforce unique bindings via `AppSettings::set_hotkey_unique`, and keep `Tab` Focus Mode handled via `consume_key` before `egui_wants_keyboard_input()`.
- **Tiled drawing (`src/canvas/renderer.rs`):** Gate wrap-around painting strictly per active `TiledPreviewMode` axis (`Grid3x3` / `Horizontal` / `Vertical`) and use `wrapped_bresenham_segment` when crossing seams.
- **Line endings & releases:** Older files such as `src/io/settings.rs`, `src/tools/filters.rs`, and `PROJECT_CONTEXT.md` use CRLF line endings. Never bump `Cargo.toml` version or cut release tags without explicit user confirmation; for releases, follow `.agents/skills/release-checklist/SKILL.md`.
