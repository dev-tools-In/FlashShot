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
// Both rendering and pointer hit testing use these same physical pixel rectangles.
fn layout(
    items: &[(u8, &'static str, i32)],
    region: Option<Rect>,
    w: i32,
    h: i32,
    dpi: u32,
) -> Vec<Button> {
    let count = items.len() as i32;
    let scale = (dpi as f32 / 96.).min(((w - 24).max(1) as f32) / (count * 45 + 16) as f32);
    let px = |n: i32| (n as f32 * scale).round() as i32;
    let gap = |k: u8| {
        px(if matches!(k, b'B' | b'V' | b'S') {
            14
        } else {
            4
        })
        .max(1)
    };
    let available = w - 2 * px(16).max(10);
    let spaces = items.iter().skip(1).map(|i| gap(i.0)).sum::<i32>();
    let compact = items.iter().map(|i| px(i.2)).sum::<i32>() + spaces > available;
    let widths = items
        .iter()
        .map(|i| {
            if compact {
                px(38).min((available - spaces) / count).max(1)
            } else {
                px(i.2)
            }
        })
        .collect::<Vec<_>>();
    let width = widths.iter().sum::<i32>() + spaces;
    let height = px(36).min((h - 24).max(1));
    let margin = px(16).max(10);
    let cy = h - height - margin;
    let (center, y) = if let Some(r) = region {
        let below = r.y + r.h + px(19);
        let above = r.y - height - px(19);
        (
            r.x + r.w / 2,
            if below <= cy {
                below
            } else if above >= margin {
                above
            } else {
                cy
            },
        )
    } else {
        (w / 2, cy - px(6))
    };
    let mut x = (center - width / 2).clamp(margin, (w - width - margin).max(margin));
    items
        .iter()
        .zip(widths)
        .enumerate()
        .map(|(i, (&(k, n, _), bw))| {
            if i > 0 {
                x += gap(k)
            }
            let r = Rect {
                x,
                y,
                w: bw,
                h: height,
            };
            x += bw;
            (k, n, r)
        })
        .collect()
}
pub fn tools(r: Rect, w: i32, h: i32, dpi: u32, after: bool) -> Vec<Button> {
    let mut items = vec![
        (b'A', "Arrow", 86),
        (b'X', "Box", 74),
        (b'R', "Cover", 86),
        (b'Z', "Undo", 82),
    ];
    if after {
        items.push((b'V', "Review pair", 126))
    } else {
        items.extend([(b'B', "Before", 94), (b'S', "Save", 82), (b'C', "Copy", 92)])
    }
    items.push((27, "Cancel", 36));
    layout(&items, Some(r), w, h, dpi)
}
pub fn review_bar(w: i32, h: i32, dpi: u32, stack: bool) -> Vec<Button> {
    layout(
        &[
            (b'V', "Edit", 78),
            (
                b'L',
                if stack { "Side by side" } else { "Stack" },
                if stack { 126 } else { 84 },
            ),
            (b'S', "Save PNG", 114),
            (b'C', "Copy pair", 116),
            (27, "Cancel", 36),
        ],
        None,
        w,
        h,
        dpi,
    )
}
// Colors here are conventional RGB. GDI accepts COLORREF in BGR order.
fn rgb(hex: u32) -> u32 {
    hex.swap_bytes() >> 8
}
unsafe fn pill(dc: HDC, r: Rect, radius: i32, color: u32) {
    let brush = CreateSolidBrush(rgb(color));
    let old = SelectObject(dc, brush);
    let pen = SelectObject(dc, GetStockObject(NULL_PEN));
    RoundRect(
        dc,
        r.x,
        r.y,
        r.x + r.w + 1,
        r.y + r.h + 1,
        radius * 2,
        radius * 2,
    );
    SelectObject(dc, pen);
    SelectObject(dc, old);
    DeleteObject(brush);
}
fn pad(r: Rect, p: i32) -> Rect {
    Rect {
        x: r.x - p,
        y: r.y - p,
        w: r.w + 2 * p,
        h: r.h + 2 * p,
    }
}
unsafe fn glyph(dc: HDC, x: i32, y: i32, size: i32, key: u8, editing: bool, fg: u32) {
    let u = |n: i32| (n * size + 9) / 18;
    let pen = CreatePen(PS_SOLID, u(2).max(1), rgb(fg));
    let prev = SelectObject(dc, pen);
    let outline = |points: &[(i32, i32)]| {
        let pts: Vec<_> = points
            .iter()
            .map(|&(a, b)| windows_sys::Win32::Foundation::POINT {
                x: x + u(a),
                y: y + u(b),
            })
            .collect();
        Polyline(dc, pts.as_ptr(), pts.len() as i32);
    };
    match key {
        b'A' => {
            outline(&[(2, 16), (15, 3)]);
            outline(&[(5, 3), (15, 3), (15, 13)])
        }
        b'X' => outline(&[(2, 3), (16, 3), (16, 15), (2, 15), (2, 3)]),
        b'R' => pill(
            dc,
            Rect {
                x: x + u(1),
                y: y + u(4),
                w: u(16),
                h: u(10),
            },
            u(2),
            fg,
        ),
        b'Z' => {
            outline(&[(6, 2), (1, 7), (6, 12)]);
            outline(&[(2, 7), (12, 7), (15, 9), (16, 12), (16, 15)])
        }
        b'S' => {
            outline(&[(2, 2), (12, 2), (16, 6), (16, 16), (2, 16), (2, 2)]);
            outline(&[(6, 2), (6, 6), (11, 6), (11, 2)]);
            outline(&[(6, 16), (6, 11), (12, 11), (12, 16)])
        }
        b'C' => {
            outline(&[(2, 12), (2, 2), (12, 2)]);
            outline(&[(6, 6), (16, 6), (16, 16), (6, 16), (6, 6)])
        }
        b'B' => {
            outline(&[
                (2, 5),
                (6, 5),
                (7, 3),
                (11, 3),
                (12, 5),
                (16, 5),
                (16, 15),
                (2, 15),
                (2, 5),
            ]);
            let old = SelectObject(dc, GetStockObject(HOLLOW_BRUSH));
            Ellipse(dc, x + u(6), y + u(7), x + u(12), y + u(13));
            SelectObject(dc, old);
        }
        b'V' if editing => {
            outline(&[(2, 13), (12, 3), (15, 6), (5, 16), (2, 16), (2, 13)]);
            outline(&[(10, 5), (13, 8)])
        }
        b'V' | b'L' => {
            outline(&[(1, 3), (17, 3), (17, 15), (1, 15), (1, 3)]);
            if key == b'L' && !editing {
                outline(&[(1, 9), (17, 9)])
            } else {
                outline(&[(9, 3), (9, 15)])
            }
        }
        _ => {
            outline(&[(4, 4), (14, 14)]);
            outline(&[(4, 14), (14, 4)])
        }
    }
    SelectObject(dc, prev);
    DeleteObject(pen);
}
unsafe fn bar(dc: HDC, editor: &Editor, buttons: &[Button], w: i32, h: i32) {
    let (Some(first), Some(last)) = (buttons.first(), buttons.last()) else {
        return;
    };
    let start = first.2;
    let px = |n: i32| (start.h * n + 18) / 36;
    let body = pad(
        Rect {
            w: last.2.x + last.2.w - start.x,
            ..start
        },
        px(7),
    );
    pill(
        dc,
        Rect {
            y: body.y + px(3),
            ..body
        },
        px(15),
        0x151620,
    );
    pill(dc, body, px(15), 0x515460);
    pill(dc, pad(body, -1), px(14), 0x1d202a);
    let mut prev = start.x;
    for &(key, name, r) in buttons {
        let active = matches!(
            (key, editor.tool),
            (b'A', Tool::Arrow) | (b'R', Tool::Cover) | (b'X', Tool::Box)
        );
        let disabled = key == b'Z' && editor.marks.is_empty();
        let hover = editor.start.is_none() && r.hit(editor.mouse);
        let primary = key == b'C' || name == "Review pair";
        if r.x - prev > px(8) {
            fill(
                dc,
                Rect {
                    x: (prev + r.x) / 2,
                    y: r.y + px(7),
                    w: 1,
                    h: px(22),
                },
                rgb(0x454a59),
            );
        }
        prev = r.x + r.w;
        let fg = if active {
            0x19211d
        } else if disabled {
            0x888e9f
        } else if primary {
            0xffffff
        } else {
            0xedeff7
        };
        if active || primary || hover && !disabled {
            let bg = match (active, primary, hover) {
                (true, _, _) => 0xd6fa89,
                (_, true, true) => 0x6c79fb,
                (_, true, false) => 0x515ee5,
                _ => 0x363b4b,
            };
            pill(dc, r, px(9), bg);
        }
        let compact = r.w <= px(44);
        let icon = px(17);
        glyph(
            dc,
            if compact {
                r.x + (r.w - icon) / 2
            } else {
                r.x + px(12)
            },
            r.y + (r.h - icon) / 2,
            icon,
            key,
            matches!(name, "Edit" | "Side by side"),
            fg,
        );
        if !compact {
            let offset = px(30);
            label(
                dc,
                Rect {
                    x: r.x + offset,
                    w: r.w - offset - px(7),
                    ..r
                },
                name,
                px(14),
                rgb(fg),
            );
        }
        if hover {
            let shortcut = match key {
                27 => "Esc".to_owned(),
                b'C' => "Enter".to_owned(),
                _ => char::from(key).to_string(),
            };
            let info = if disabled {
                "Nothing to undo".to_owned()
            } else {
                format!("{name}   ·   {shortcut}")
            };
            let tw = px(154).min(w - 8);
            let tip = Rect {
                x: (r.x + r.w / 2 - tw / 2).clamp(4, (w - tw - 4).max(4)),
                y: if body.y + body.h + px(46) < h {
                    body.y + body.h + px(10)
                } else {
                    body.y - px(39)
                },
                w: tw,
                h: px(30),
            };
            pill(dc, tip, px(8), 0x171923);
            label(dc, tip, &info, px(13), rgb(0xf7f8ff));
        }
    }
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
    bar(dc, editor, buttons, w, h);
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
    #[test]
    fn floating_bars_separate_targets_and_keep_a_screen_margin() {
        for (w, h, dpi) in [
            (1920, 1080, 96),
            (1920, 1080, 120),
            (1280, 720, 192),
            (640, 480, 144),
            (360, 640, 192),
        ] {
            for region in [
                Rect {
                    x: 0,
                    y: 0,
                    w: 18,
                    h: 22,
                },
                Rect {
                    x: w - 20,
                    y: h - 28,
                    w: 20,
                    h: 28,
                },
                Rect { x: 0, y: 0, w, h },
            ] {
                for buttons in [
                    tools(region, w, h, dpi, false),
                    tools(region, w, h, dpi, true),
                    review_bar(w, h, dpi, true),
                ] {
                    for (_, _, r) in &buttons {
                        assert!(
                            r.x >= 8 && r.y >= 8 && r.x + r.w <= w - 8 && r.y + r.h <= h - 8,
                            "{r:?} in {w}x{h}"
                        );
                    }
                    assert!(
                        buttons.windows(2).all(|p| p[0].2.x + p[0].2.w < p[1].2.x),
                        "Need gaps between controls"
                    );
                }
            }
        }
    }
    #[test]
    fn after_requires_a_single_review_action_before_export() {
        let buttons = tools(
            Rect {
                x: 0,
                y: 0,
                w: 500,
                h: 300,
            },
            1920,
            1080,
            120,
            true,
        );
        assert!(buttons.iter().any(|b| b.0 == b'V'));
        assert!(
            !buttons.iter().any(|b| matches!(b.0, b'C' | b'S')),
            "Copy and Save are misleading before review"
        );
    }
}
