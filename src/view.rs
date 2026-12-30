#![allow(unsafe_op_in_unsafe_fn)]
use crate::editor::Editor;
use crate::win::*;
use flashshot::{Image, Rect, Tool};
use windows_sys::Win32::Foundation::RECT;
use windows_sys::Win32::Graphics::Gdi::*;
type Button = (u8, &'static str, Rect);
fn bounds(r: Rect) -> RECT {
    RECT {
        left: r.x,
        top: r.y,
        right: r.x + r.w,
        bottom: r.y + r.h,
    }
}
unsafe fn fill(dc: HDC, r: Rect, color: u32) {
    let brush = CreateSolidBrush(color);
    FillRect(dc, &bounds(r), brush);
    DeleteObject(brush);
}
unsafe fn label(dc: HDC, r: Rect, s: &str, sz: i32, color: u32) {
    let font = CreateFontW(
        -sz,
        0,
        0,
        0,
        600,
        0,
        0,
        0,
        1,
        0,
        0,
        4,
        0,
        wide("Segoe UI").as_ptr(),
    );
    let old = SelectObject(dc, font);
    SetBkMode(dc, TRANSPARENT as i32);
    SetTextColor(dc, color);
    DrawTextW(
        dc,
        wide(s).as_ptr(),
        -1,
        &mut bounds(r),
        DT_CENTER | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX,
    );
    SelectObject(dc, old);
    DeleteObject(font);
}
pub fn pair(before: &Image, after: &Image, vertical: bool) -> Option<Image> {
    if (before.w, before.h) != (after.w, after.h) {
        return None;
    }
    let width = before.w.max(94);
    let height = before.h;
    let (dx, dy) = if vertical {
        (0, height + 46)
    } else {
        (width + 14, 0)
    };
    let w = width + 28 + dx;
    let h = height + 60 + dy;
    let out = Image::blank(w, h, 0)?;
    unsafe {
        let surface = Surface::new(w, h)?;
        fill(surface.dc, Rect { x: 0, y: 0, w, h }, 0xf8f5f3);
        for (x, y, s, im, color) in [
            (14, 0, "BEFORE", before, 0x354db1),
            (14 + dx, dy, "AFTER", after, 0x466d14),
        ] {
            label(
                surface.dc,
                Rect {
                    x,
                    y: y + 4,
                    w: 88,
                    h: 38,
                },
                s,
                16,
                color,
            );
            draw_image(
                surface.dc,
                im,
                Rect {
                    x,
                    y: y + 46,
                    w: im.w,
                    h: im.h,
                },
            );
        }
        Some(surface.image(out))
    }
}
pub fn tools(r: Rect, w: i32, h: i32, dpi: u32, after: bool) -> Vec<Button> {
    let items = [
        (b'A', "Arrow"),
        (b'X', "Box"),
        (b'R', "Cover"),
        (b'Z', "Undo"),
        if after {
            (b'V', "Review")
        } else {
            (b'B', "Before")
        },
        (b'S', "Save"),
        (b'C', "Copy"),
        (27, "Cancel"),
    ];
    let bw = (82 * dpi as i32 / 96).min((w - 16) / 8).max(1);
    let bh = (40 * dpi as i32 / 96).min(h);
    let x = (r.x + (r.w - bw * 8) / 2).clamp(0, (w - 8 * bw).max(0));
    let y = if r.y + r.h + bh + 10 <= h {
        r.y + r.h + 10
    } else if r.y >= bh + 10 {
        r.y - bh - 10
    } else {
        h - bh
    };
    items
        .into_iter()
        .enumerate()
        .map(|(i, (key, name))| {
            (
                key,
                name,
                Rect {
                    x: x + i as i32 * bw,
                    y,
                    w: bw,
                    h: bh,
                },
            )
        })
        .collect()
}
pub fn review_bar(w: i32, h: i32, dpi: u32, stack: bool) -> Vec<Button> {
    let bh = 44 * dpi as i32 / 96;
    let bw = (120 * dpi as i32 / 96).min(w / 5);
    [
        (b'V', "Edit"),
        (b'L', if stack { "Side by side" } else { "Stack" }),
        (b'S', "Save PNG"),
        (b'C', "Copy pair"),
        (27, "Cancel"),
    ]
    .into_iter()
    .enumerate()
    .map(|(i, (k, n))| {
        (
            k,
            n,
            Rect {
                x: (w - bw * 5) / 2 + i as i32 * bw,
                y: h - bh - 16,
                w: bw,
                h: bh,
            },
        )
    })
    .collect()
}
pub unsafe fn paint(
    dc: HDC,
    editor: &Editor,
    dark: &Image,
    review: Option<&Image>,
    buttons: &[Button],
    dpi: u32,
) {
    let (w, h) = (dark.w, dark.h);
    let unit = dpi as i32;
    let full = Rect { x: 0, y: 0, w, h };
    if let Some(pair) = review {
        fill(dc, full, 0x241b18);
        let free = h - 80 * unit / 96;
        let scale = ((w - 32) as f64 / pair.w as f64)
            .min(free as f64 / pair.h as f64)
            .min(1.);
        let (pw, ph) = (
            (pair.w as f64 * scale) as i32,
            (pair.h as f64 * scale) as i32,
        );
        SetStretchBltMode(dc, HALFTONE);
        draw_image(
            dc,
            pair,
            Rect {
                x: (w - pw) / 2,
                y: (free - ph) / 2,
                w: pw,
                h: ph,
            },
        );
        SetStretchBltMode(dc, COLORONCOLOR);
    } else {
        draw_image(dc, dark, full);
        if let Some(r) = editor.preview() {
            if let Some(out) = editor.output() {
                draw_image(dc, &out, r)
            } else {
                let saved = SaveDC(dc);
                IntersectClipRect(dc, r.x, r.y, r.x + r.w, r.y + r.h);
                draw_image(dc, &editor.frame, full);
                RestoreDC(dc, saved);
            }
            let brush = CreateSolidBrush(0x76ffda);
            FrameRect(
                dc,
                &bounds(Rect {
                    x: r.x - 1,
                    y: r.y - 1,
                    w: r.w + 2,
                    h: r.h + 2,
                }),
                brush,
            );
            DeleteObject(brush);
            if editor.region.is_none() {
                let dims = Rect {
                    x: r.x.min(w - 136).max(0),
                    y: if r.y >= 39 {
                        r.y - 39
                    } else {
                        (r.y + r.h + 6).min(h - 34)
                    },
                    w: 136,
                    h: 32,
                };
                fill(dc, dims, 0x28211c);
                label(dc, dims, &format!("{} × {}", r.w, r.h), 16, 0xffffff);
            }
        } else {
            let hint = if editor.annotate {
                "FlashShot   /   Drag to mark up     •     Esc to cancel"
            } else {
                "FlashShot   /   Drag to copy     •     Shift to edit     •     Esc to cancel"
            };
            let width = (536 * unit / 96).min(w);
            let banner = Rect {
                x: (w - width) / 2,
                y: 26,
                w: width,
                h: 42 * unit / 96,
            };
            fill(dc, banner, 0x28211c);
            label(dc, banner, hint, 15 * unit / 96, 0xffffff);
        }
    }
    for &(key, name, r) in buttons {
        let active = matches!(
            (key, editor.tool),
            (b'A', Tool::Arrow) | (b'R', Tool::Cover) | (b'X', Tool::Box)
        );
        let bg = if key == b'C' {
            0xcb4a36
        } else if active {
            0x76ffda
        } else if r.hit(editor.mouse) {
            0x514841
        } else {
            0x28211c
        };
        fill(dc, r, bg);
        label(
            dc,
            r,
            name,
            (15 * unit / 96).min(r.w / 5).max(10),
            if active { 0x212020 } else { 0xffffff },
        );
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn labels_never_cover_images() {
        let a = Image::blank(100, 20, 0x112233).unwrap();
        let b = Image::blank(100, 20, 0x998877).unwrap();
        for vertical in [false, true] {
            let out = pair(&a, &b, vertical).unwrap();
            assert_eq!(out.pixels.iter().filter(|p| **p == 0x112233).count(), 2000);
            assert_eq!(out.pixels.iter().filter(|p| **p == 0x998877).count(), 2000);
            assert_eq!(out.h > 100, vertical);
        }
    }
    #[test]
    fn toolbar_fits_at_edges() {
        for r in [
            Rect {
                x: 0,
                y: 0,
                w: 10,
                h: 10,
            },
            Rect {
                x: 1190,
                y: 760,
                w: 10,
                h: 30,
            },
        ] {
            let buttons = tools(r, 1200, 800, 144, false);
            assert!(buttons.len() >= 7);
            for (_, _, a) in buttons {
                assert!(a.x >= 0 && a.x + a.w <= 1200 && a.y >= 0 && a.y + a.h <= 800);
            }
        }
    }
}
