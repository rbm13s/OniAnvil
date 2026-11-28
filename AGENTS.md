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
