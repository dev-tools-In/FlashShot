#![allow(unsafe_op_in_unsafe_fn)]
use flashshot::{Image, Point, Rect};
use std::{mem::size_of, ptr::*};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    System::{DataExchange::*, Memory::*},
    UI::{HiDpi::*, WindowsAndMessaging::*},
};
pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Display {
    pub area: Rect,
    pub dpi: u32,
    id: usize,
}
pub unsafe fn monitor(p: Point) -> Option<Display> {
    let handle = MonitorFromPoint(POINT { x: p.0, y: p.1 }, MONITOR_DEFAULTTONULL);
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    if GetMonitorInfoW(handle, &mut info) == 0 {
        return None;
    }
    let a = info.rcMonitor;
    let mut dpi = 96;
    let mut dy = 96;
    if GetDpiForMonitor(handle, MDT_EFFECTIVE_DPI, &mut dpi, &mut dy) < 0 {
        return None;
    }
    Some(Display {
        area: Rect {
            x: a.left,
            y: a.top,
            w: a.right - a.left,
            h: a.bottom - a.top,
        },
        dpi,
        id: handle as usize,
    })
}
fn info(w: i32, h: i32) -> BITMAPINFO {
    BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: 40,
            biWidth: w,
            biHeight: -h,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            ..Default::default()
        },
        ..Default::default()
    }
}
// Own the DC, the selected DIB and its mapped bytes together.
pub struct Surface {
    pub dc: HDC,
    bmp: HBITMAP,
    old: HGDIOBJ,
    bits: *mut u32,
}
impl Surface {
    pub unsafe fn new(w: i32, h: i32) -> Option<Self> {
        let dc = CreateCompatibleDC(null_mut());
        if dc.is_null() {
            return None;
        }
        let mut ptr = null_mut();
        let bmp = CreateDIBSection(dc, &info(w, h), DIB_RGB_COLORS, &mut ptr, null_mut(), 0);
        if bmp.is_null() {
            DeleteDC(dc);
            return None;
        }
        let old = SelectObject(dc, bmp);
        if old.is_null() {
            DeleteObject(bmp);
            DeleteDC(dc);
            return None;
        }
        Some(Self {
            dc,
            bmp,
            old,
            bits: ptr.cast(),
        })
    }
    pub unsafe fn image(&self, mut out: Image) -> Image {
        GdiFlush();
        copy_nonoverlapping(self.bits, out.pixels.as_mut_ptr(), out.pixels.len());
        for p in &mut out.pixels {
            *p &= 0xffffff
        }
        out
    }
}
impl Drop for Surface {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            DeleteObject(self.bmp);
            DeleteDC(self.dc);
        }
    }
}
pub unsafe fn draw_image(dc: HDC, im: &Image, r: Rect) {
    StretchDIBits(
        dc,
        r.x,
        r.y,
        r.w,
        r.h,
        0,
        0,
        im.w,
        im.h,
        im.pixels.as_ptr().cast(),
        &info(im.w, im.h),
        DIB_RGB_COLORS,
        SRCCOPY,
    );
}
unsafe fn read_screen(dc: HDC, a: Rect) -> Option<Image> {
    let pixels = Image::blank(a.w, a.h, 0)?;
    let surface = Surface::new(a.w, a.h)?;
    if BitBlt(
        surface.dc,
        0,
        0,
        a.w,
        a.h,
        dc,
        a.x,
        a.y,
        SRCCOPY | CAPTUREBLT,
    ) == 0
    {
        return None;
    }
    Some(surface.image(pixels))
}
pub unsafe fn grab(a: Rect) -> Option<Image> {
    let screen = GetDC(null_mut());
    if screen.is_null() {
        return None;
    }
    let out = read_screen(screen, a);
    ReleaseDC(null_mut(), screen);
    out
}

fn write_dib(im: &Image, words: &mut [u32]) {
    words[..10].copy_from_slice(&[40, im.w as u32, im.h as u32, 0x00200001, 0, 0, 0, 0, 0, 0]);
    let stride = im.w as usize;
    for (out, row) in words[10..]
        .chunks_exact_mut(stride)
        .zip(im.pixels.chunks_exact(stride).rev())
    {
        out.copy_from_slice(row);
    }
}
pub unsafe fn clipboard(hwnd: HWND, im: &Image) -> bool {
    let count = 10 + im.pixels.len();
    let mem = GlobalAlloc(GMEM_MOVEABLE, count * 4);
    if mem.is_null() {
        return false;
    }
    let ptr = GlobalLock(mem);
    if ptr.is_null() {
        GlobalFree(mem);
        return false;
    }
    write_dib(im, std::slice::from_raw_parts_mut(ptr.cast::<u32>(), count));
    GlobalUnlock(mem);
    for n in 0..6 {
        if OpenClipboard(hwnd) != 0 {
            // CF_DIB takes ownership of the movable allocation only on successful handoff.
            let ok = EmptyClipboard() != 0 && !SetClipboardData(8, mem).is_null();
            CloseClipboard();
            if ok {
                return true;
            }
            break;
        }
        if n < 5 {
            std::thread::sleep(std::time::Duration::from_millis(8));
        }
    }
    GlobalFree(mem);
    false
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clipboard_header_and_pixels_are_bottom_up() {
        let mut src = Image::blank(2, 2, 0).unwrap();
        src.pixels = vec![1, 2, 3, 4];
        let mut words = [0u32; 14];
        write_dib(&src, &mut words);
        assert_eq!(words[..4], [40, 2, 2, 0x00200001]);
        assert_eq!(words[10..], [3, 4, 1, 2]);
    }
    #[test]
    fn capture_fixture_preserves_orientation_and_rgb() {
        unsafe {
            let fixture = Image {
                w: 2,
                h: 2,
                pixels: vec![0xff0000, 0xff00, 0xff, 0x221144],
            };
            let surface = Surface::new(2, 2).expect("GDI surface");
            draw_image(
                surface.dc,
                &fixture,
                Rect {
                    x: 0,
                    y: 0,
                    w: 2,
                    h: 2,
                },
            );
            let actual = read_screen(
                surface.dc,
                Rect {
                    x: 0,
                    y: 0,
                    w: 2,
                    h: 2,
                },
            )
            .expect("capture");
            assert_eq!(fixture.pixels, actual.pixels);
        }
    }
}
