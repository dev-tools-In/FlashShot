# FlashShot • Windows build plan

**Decision proposed for v0.1** — Build a small Rust tray app for Windows 11 x64. Drag once to copy a region. When a fix needs explaining, turn two captures of the same area into a single labeled image. No account, network requests, or permanent capture history.

## The first 20 seconds

Imagine a checkout button that clips its label. Press **Ctrl + Alt + A**, draw around the checkout panel, cover the customer email with **R**, then choose **Before**. Apply the CSS fix in the editor. Press **Ctrl + Alt + B** and review the same rectangle on the updated page. Press **Enter** to copy a labeled Before / After PNG-compatible image. Paste it into a GitHub PR, issue, or chat.

For an ordinary screenshot, **Ctrl + Alt + S** and a single drag finish the job. The second workflow must never add a confirmation to the first.

## Interaction contract

| Action | Proposed behavior |
|---|---|
| Quick capture | Freeze the display under the pointer. Drag in any direction. Releasing a valid rectangle copies it and dismisses the overlay. No intermediate editor. |
| Mark up | Use the separate capture shortcut or hold Shift on release. Show a floating toolbar outside the crop when space allows. Offer arrow, rectangle, solid cover, undo, Copy, Save PNG and Before. |
| Start a pair | Keep the flattened, masked first crop, monitor identity, physical rectangle, DPI and mask coordinates in memory. Discard the original full frame. Show a tray badge while waiting. |
| Capture After | Recheck the display, origin, scale and dimensions. On mismatch, offer to reselect or cancel. On success, preview the same crop with suggested covers. A page can move even if the display stays put, so always require review. |
| Finish a pair | Let the user adjust the second image's covers, recapture it, switch between side by side and stacked, then copy or save one flattened image. No intermediate clipboard write. |
| Escape | Cancel the current selection or return from review to the pending pair. A separate **Discard pair** command clears it. Clear it on session lock, exit, or after ten minutes. |
| Shortcut conflict | Make shortcuts configurable in the tray. On registration failure identify the affected command and offer another binding. Leave Print Screen and Win + Shift + S alone. |

**Constraints.** One monitor per selection, including on a multi-monitor desktop. Start with SDR. No scrolling capture, cloud links, account, image library, automatic secret detection or cross-monitor stitching for v0.1. Settings are local and startup at login is opt-in.

## Why this workflow

[Snipping Tool](https://support.microsoft.com/en-gb/windows/apps/use-snipping-tool-to-capture-screenshots) already covers screenshots, OCR and video. [ShareX](https://getsharex.com/docs/region-capture) supports repeating a region and has an [image comparer](https://getsharex.com/docs/image-comparer). [HymmStack](https://hymmshot.com/hymmstack/index.html) combines screenshots. Our hypothesis is that one continuous shortcut-driven workflow can reduce the time from a visible bug to a shareable comparison. Validate this before expanding the feature list.

## Technical decisions

| Area | Starting design | Change it if… |
|---|---|---|
| Runtime | Rust stable, x64 MSVC release build and Microsoft's [windows crate](https://learn.microsoft.com/en-gb/windows/dev-environment/rust/rust-for-windows). Native Win32 tray, message loop and global shortcuts. | A measured bottleneck justifies a change. [Blood for Windows](https://github.com/anomalyco/blood/blob/dev/docs/windows-bootstrap.md) is experimental. Keep a Blood benchmark separate from the release path. |
| Capture | A single [GDI BitBlt](https://learn.microsoft.com/en-us/windows/win32/api/wingdi/nf-wingdi-bitblt) into a top-down 32-bit DIB before showing the overlay. Never poll the screen while idle. | Timing, HDR, or correctness fails. Compare a [Windows.Graphics.Capture](https://learn.microsoft.com/en-us/windows/uwp/audio-video-camera/screen-capture) prototype on the same hardware. |
| Coordinates | Per-monitor DPI awareness v2. Work in signed physical desktop pixels, then convert to monitor-local pixels, clamp to bounds and normalize reversed drags. | Any DPI test shifts a selection. Fix the mapping before adding features. |
| Rendering | Win32 borderless topmost overlay with Direct2D. A shared scene model describes crop, arrows and covers. Render exports at native resolution, without toolbar or dimming. | Preview and export disagree. Compare against pixel fixtures. |
| Output | Publish an opaque CF_DIB for immediate paste. Encode PNG on a worker for explicit saves. Test registered PNG if a target app needs it. See [clipboard formats](https://learn.microsoft.com/en-us/windows/win32/dataxchg/clipboard-formats). | A named paste target fails fidelity tests. Retry a busy clipboard for a bounded interval and offer Retry or Save. |
| Storage | No database. Keep one pending pair in RAM. Store only versioned preferences in the user-local app data directory. No screenshots in logs or temporary files. | Users explicitly ask for history, which would require a separate retention decision. |

Keep unsafe Win32 calls behind small wrappers that own and release their handles. Maintain a pure Rust core for geometry, state transitions, masks and composition. Keep the UI thread responsive, allow only one active capture, and ignore repeated shortcut events during a transition. A capture error must return to the tray without exporting a stale frame.

### Privacy and failure cases

- Apply solid covers directly to exported pixels. Never include unmasked originals, edit layers, or source thumbnails in output. Undo is available only while editing that frame. A missed area is still visible, so the final review matters.
- Ordinary Copy sends the result to the system clipboard. Windows clipboard history, sync or third-party managers can retain it. Do not promise that a local app controls the clipboard after export.
- Dismiss overlays on display changes, lock or loss of the active desktop. Respect protected surfaces. Never attempt to recover content blocked by Windows.
- Reserve memory for the active screen only. A 3840 × 2160 BGRA frame occupies about 31.6 MiB. Release full frames promptly and reject unsafe output dimensions before allocating.

## Proposed implementation order

Estimates assume one developer, access to a second display for testing and no installer signing work. Re-estimate after the first milestone.

| Milestone | Estimate | Exit test |
|---|---:|---|
| 1 · Prove the capture loop | 1–2 days | A tray shortcut freezes one display, draws a rectangle, copies a correctly sized image and restores focus. Escape leaves the clipboard unchanged. Print local timings. |
| 2 · Finish everyday capture | 2–3 days | Confirm mixed scaling and negative display origins. Add adjustable shortcuts, PNG save, clipboard recovery, solid cover, arrow, box and undo. Test in Paint and two real paste destinations. |
| 3 · Build the comparison | 2–3 days | Store Before, recapture After, review masks, switch layout, copy once. Verify cancellation, timeouts, moved windows and changed displays. |
| 4 · Test and package | 2–3 days | Run timing and memory checks, five short usability trials, clean-machine launch and uninstall checks. Produce a portable release candidate and performance notes. |

**Total estimate** — 7–11 development days for a testable preview. A signed public release, SmartScreen reputation, wider compatibility testing and distribution are separate work.

## Benchmarks and release gates

These are proposed targets. No FlashShot performance measurements exist yet.

| Metric | Initial target | Measurement |
|---|---:|---|
| Warm shortcut to usable selection | p95 ≤ 100 ms | From receipt of WM_HOTKEY to first presented frozen frame that accepts input. Validate against video. |
| Mouse release to paste-ready | p95 ≤ 50 ms | Plain 1200 × 800 crop, clipboard available. End after successful clipboard close. |
| Idle cost | ≤ 20 MiB private working set and < 0.1% average CPU | Sample for 60 seconds after settling, tray only and no pending pair. |
| Correctness | 0 misplaced pixels in reference crops and 0 exposed covered pixels | Synthetic grid at 100%, 125%, 150% and 200% scaling. Include reverse drags, screen edges, a monitor left of primary and a size change mid-capture. |
| Stability | No sustained growth in GDI handles or memory | Repeat 500 capture, cancel and export cycles. Compare settled usage in successive batches. |
| Workflow | Median time at least 30% shorter for a two-image bug report | Five users perform the same sample task with FlashShot and their current tool. Alternate order, include paste time and require correct masking. Treat this as exploratory. |

Record CPU, GPU, resolution, scaling, OS build and release version. Run 100 warm trials at 1080p and 4K SDR separately, plus ten cold launches. Publish medians and p95, report failures and separate idle from peak memory. Compare visible outcomes against Snipping Tool and ShareX using the same capture size and clipboard destination. Avoid comparing internal timestamps with external video timings.

**Go / no-go.** If basic capture is slow, profile acquisition, presentation and clipboard work separately. If people prefer their current comparison workflow, keep quick capture usable and revisit the paired interaction before adding more tools.

## Later releases

1. **v0.2 · Offline OCR and text labels.** Evaluate packaging first. Microsoft's [Windows.Media.Ocr](https://learn.microsoft.com/en-us/uwp/api/windows.media.ocr) documents a package identity requirement for desktop apps. Decide between an MSIX build and a separate local engine for portable use. Feed OCR only the flattened visible pixels.
2. **v0.3 · Recording.** Prototype [Windows.Graphics.Capture and video encoding](https://learn.microsoft.com/en-us/windows/uwp/audio-video-camera/screen-capture-video) for a selected region. Start with silent MP4, a visible recording indicator, stop shortcut and file recovery tests. Measure frame loss and CPU cost separately from screenshots.
3. **Only after feedback** — scrolling captures, pinned reference images, presets, and optional image differences. Prioritize actual repeated requests.
