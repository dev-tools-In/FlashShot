# Contributing to FlashShot

Use [GitHub Issues](https://github.com/dev-tools-In/FlashShot/issues/new/choose) for reproducible bugs and feature ideas. Please use [private reporting](SECURITY.md) for security or privacy problems. Use sample data in screenshots.

## Run the Windows checks

Install Visual Studio C++ Build Tools, a Windows SDK with the resource compiler and Rust via rustup. In a PowerShell session at the repository root, run

```powershell
rustup toolchain install stable-x86_64-pc-windows-msvc --profile minimal --component rustfmt,clippy
$env:RUSTUP_TOOLCHAIN = 'stable-x86_64-pc-windows-msvc'
cargo fmt --all --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked --release
```

The automated tests use synthetic pixels and an offscreen window. They leave your desktop and clipboard alone. For an idle measurement, exit any running copy, run `.\check-idle.ps1 -Exe .\target\release\flashshot.exe` and leave it idle for 60 seconds. The script asks only its own instance to quit.

## Find the relevant code

| File | Responsibility |
| --- | --- |
| [src/lib.rs](src/lib.rs) | Pixel operations and PNG encoding |
| [src/editor.rs](src/editor.rs) | Selection and markup gestures |
| [src/win.rs](src/win.rs) | Windows capture and clipboard |
| [src/view.rs](src/view.rs) | Overlay, toolbar and comparison rendering |
| [src/tray.rs](src/tray.rs) | Tray menu and shortcuts |

[The original design](PLAN.md) includes proposed features and performance targets. See the [README](README.md) for current behavior.

## Before opening a pull request

Describe the problem and how you tested the change. Include a regression test for a bug where practical. For UI changes, include an example using synthetic content. For performance claims, describe the machine, display setup, sample count and timing boundaries.

Check the relevant paths on Windows when changing capture or export behavior.

- Paste a quick copy into Paint and a browser issue editor. Cancel a second selection and check the clipboard is unchanged.
- Try a display left of the primary monitor and different scaling factors. Change scaling between captures.
- Save a covered PNG, check the overwrite prompt and inspect the exported pixels in another viewer.
- Compare two captures with the subject in different positions. Check covers, both layouts, editing, cancel and retake.

## Make a release

The workflow builds and tests the app. A maintainer publishes it by hand.

1. Raise `version` in `Cargo.toml`, run `cargo build` to update `Cargo.lock`, and merge to `main`.
2. Push a `vX.Y.Z` tag and wait for the Windows workflow to pass.
3. Download the `FlashShot-windows-x64` artifact from that run. It is kept for 14 days.
4. Create the GitHub release with `FlashShot.exe`, a `FlashShot-vX.Y.Z-windows-x64.zip` and `SHA256SUMS.txt`. The artifact's checksum file covers only the executable, so add a line for the ZIP.
