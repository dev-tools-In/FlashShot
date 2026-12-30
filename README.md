# <img src="docs/media/icon.png" alt="" width="32" height="32"> FlashShot

**Capture a region once. Show what changed in one image.** FlashShot is a portable Windows 11 screenshot tool written in Rust. Copy a quick crop, mark up a bug, or capture the same spot twice for a labeled before-and-after comparison.

**[Download FlashShot.exe](https://github.com/dev-tools-In/FlashShot/releases/latest/download/FlashShot.exe)** · [Release notes, ZIP and checksums](https://github.com/dev-tools-In/FlashShot/releases/latest) · [MIT license](LICENSE)

[![Windows build and tests](https://github.com/dev-tools-In/FlashShot/actions/workflows/windows.yml/badge.svg?branch=main)](https://github.com/dev-tools-In/FlashShot/actions/workflows/windows.yml)

![FlashShot demo showing selection, an opaque cover over an email, an arrow pointing at a clipped button, and a comparison with the fix](docs/media/flashshot.gif)

*15-second scripted walkthrough using FlashShot’s Windows renderer and a sample checkout. [View the finished PNG](docs/media/comparison.png).*

## Take your first screenshot

1. Download and run `FlashShot.exe` on **Windows 11 x64**. This build is unsigned. It needs no installer or account.
2. Look for the lightning bolt in the notification area. It may be under the overflow arrow.
3. Press **Ctrl + Alt + S**, drag around a region and release. Paste with **Ctrl + V**.

**Capturing private details?** Start with **Ctrl + Alt + A** so you can cover them before copying. Quick copy sends the unedited crop straight to the Windows clipboard.

| Shortcut | Action |
| --- | --- |
| **Ctrl + Alt + S** | Quick copy. Hold **Shift** as you release to edit first. |
| **Ctrl + Alt + A** | Select a region and open the markup toolbar. |
| **Ctrl + Alt + B** | Capture the same region again after choosing **Before**. |
| **Esc** or right-click in the overlay | Cancel. A pending Before stays available for another attempt. |

Click the tray icon for Quick copy. Right-click for commands, **Discard pair**, **Switch keys** or **Quit**. If a shortcut is busy, switch the three keys from **S / A / B** to **Q / E / W** or **7 / 8 / 9**. All sets use **Ctrl + Alt**.

## Show a fix in one image

| Mark up the problem | Review the fix |
| --- | --- |
| [![An arrow points to a clipped checkout button and a cover hides the email](docs/media/markup.png)](docs/media/markup.png) | [![The comparison toolbar below a labeled pair of checkout panels](docs/media/review.png)](docs/media/review.png) |

1. **Select the problem.** Press **Ctrl + Alt + A** and drag. Choose **R** for an opaque cover, **A** for an arrow or **X** for a box. Drag to draw. **Z** undoes the last mark.
2. **Keep the first image.** Choose **Before** or press **B**. FlashShot keeps one flattened crop in memory. For a single screenshot, press **Enter** to copy or **S** to save a PNG here.
3. **Capture the fix.** Keep the window in place, make the change and press **Ctrl + Alt + B**. Check the suggested covers. If the content moved, undo and redraw them.
4. **Review and share.** Choose **Review pair** or press **V**. Press **L** to switch between stacked and side-by-side layouts, or **V** to edit the second image. Press **Enter** or **C** to copy the pair, or **S** to save a PNG.

## Privacy and limits

- FlashShot has no upload feature or screenshot history. It saves a PNG only when you ask. Its only saved preference is the shortcut set in `%LOCALAPPDATA%\FlashShot\keys.txt`.
- Covers replace pixels in exported images. Check both images before sharing. Windows clipboard history and other apps may retain anything you copy.
- A pending Before expires after about ten minutes. Locking the session, changing display configuration, discarding the pair or quitting clears it.
- Select within one display at a time. Use SDR. Protected video and secure desktops may appear blank or be unavailable. Images, including comparisons, are limited to 40 million pixels and 32,768 pixels per side. Saving large PNGs can briefly pause the editor.
- FlashShot leaves Windows startup, Print Screen and Win + Shift + S unchanged. To update, quit from the tray and replace the executable.

## Build from source

Install Rust stable for x64 MSVC, Visual Studio C++ Build Tools and the Windows SDK with the resource compiler. Run these commands in PowerShell from the repository root.

```powershell
cargo +stable-x86_64-pc-windows-msvc test --locked
cargo +stable-x86_64-pc-windows-msvc build --release --locked
```

The default output is `target\release\flashshot.exe`.

[Contributing and testing](CONTRIBUTING.md) · [Report a bug](https://github.com/dev-tools-In/FlashShot/issues/new/choose) · [Report a security issue privately](SECURITY.md)
