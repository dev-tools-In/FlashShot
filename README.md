# FlashShot

Portable native screenshot utility for **Windows 11 x64**. This is an unsigned 0.1.0 preview. Launch `FlashShot.exe` once. Look for the purple lightning bolt in the notification area, possibly under the overflow arrow. No installer, login or background service is needed.

## Try it

| Default shortcut | What happens |
|---|---|
| Ctrl + Alt + S | Freeze the screen under the pointer. Drag and release to copy an image. Hold Shift when releasing to edit instead. |
| Ctrl + Alt + A | Drag to select a region and open the editing toolbar. |
| Ctrl + Alt + B | Recapture the same area as a pending Before image. Check your masks, then choose Review. |
| Esc or right click during capture | Cancel without exporting the current capture. A pending Before remains available. |

Click the tray icon for Quick copy. Right-click it for capture commands, Discard pair, alternate shortcut sets or Quit. If a shortcut is marked busy, cycle to another set. The three key sets use Ctrl + Alt with **S / A / B**, **Q / E / W**, or **7 / 8 / 9**. Only the selected preset is persisted, in `%LOCALAPPDATA%\FlashShot\keys.txt`. FlashShot does not change Print Screen, Win + Shift + S or Windows startup settings.

### Annotate a screenshot

Use the toolbar or press **A** for an arrow, **X** for a box, or **R** for an opaque cover. Drag inside your crop. **Z** undoes the last mark. Press **Enter** or **C** to copy, or **S** to save a PNG. Paste with Ctrl + V in the destination app.

### Create a comparison

1. Open Mark up, select the affected area, then add any covers and annotations. Press **B** or choose **Before**. This keeps one flattened crop in memory and replaces any earlier pending image.
2. Change the content while keeping the window in position. Press **Ctrl + Alt + B**. Check the suggested covers and adjust them with Undo and Cover if the content moved.
3. Choose **Review** or press **V**. The first Copy or Save action on the second crop also opens this review. Use **L** to change layout or **V** to edit the second crop again.
4. Press **Enter** to copy the labeled comparison or **S** to save it. To retake only the second capture, cancel and use Capture after again.

**Privacy.** Quick copy sends the unedited crop directly to the Windows clipboard. Use Mark up from the start if the image contains private information. Always check both crops. Covers are burned into exported pixels. The system clipboard, its history and third-party tools can retain copies. FlashShot has no upload feature or local screenshot history. A pending comparison expires after about ten minutes and is cleared on session lock, display change, discard or exit.

## Preview scope

- Selection is confined to one display at a time. Use SDR. Protected video and secure desktops can appear blank or be unavailable.
- The current renderer is GDI, including the double-buffered overlay. PNG encoding runs synchronously on explicit save. Big images can pause the editor. Single frames and finished comparison images are limited to 40 million pixels and 32,768 pixels per side.
- OCR, recording, scrolling capture, direct text entry and pinning are future work. See [the original design](PLAN.md) for proposed targets.
- This build has no code-signing certificate. There is no automatic updater. Quit via the tray before replacing the executable.

## Build and test

Use Rust stable for x64 MSVC, Visual Studio C++ Build Tools and a Windows SDK with the resource compiler. Run these commands from the repository root in PowerShell.

```powershell
cargo +stable-x86_64-pc-windows-msvc test --locked
cargo +stable-x86_64-pc-windows-msvc build --release --locked
```

The executable is in `target\release\flashshot.exe` unless you set CARGO_TARGET_DIR. The MSVC build embeds the icon, version information and C runtime. Source layout follows the workflow. `lib.rs` handles pixels and encoding, `editor.rs` handles gestures, `win.rs` handles GDI and the clipboard, `view.rs` draws the UI and comparison, and `tray.rs` manages shortcuts.

The tests use synthetic colors and an offscreen HWND. They do not capture your desktop or overwrite the clipboard. To measure an idle launch, quit any running FlashShot, then run `.\check-idle.ps1 -Exe .\target\release\flashshot.exe`. The script checks its own process ID, waits 60 seconds and asks only that process to quit. Leave it idle during the measurement.

### Manual release checks

- Test CF_DIB paste in Paint, a browser issue editor and chat. Confirm cancel leaves existing clipboard content intact.
- Test selections across displays at different scales, including a monitor left of primary. Cancel a selection, change scaling, and repeat.
- Validate the live Save dialog, file overwrite prompt and a covered PNG in a separate viewer.
- Measure warm capture and paste-ready times on physical displays before making speed claims.
