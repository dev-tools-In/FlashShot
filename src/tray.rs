#![allow(unsafe_op_in_unsafe_fn)]
use crate::win::wide;
use std::{mem::size_of, ptr::null_mut};
use windows_sys::Win32::{
    Foundation::*,
    UI::{Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*},
};
pub const CALLBACK: u32 = WM_APP + 1;
const KEYS: [[u8; 3]; 3] = [*b"SAB", *b"QEW", *b"789"];
pub const QUICK: usize = 1;
pub const EDIT: usize = 2;
pub const AFTER: usize = 3;
pub const CLEAR: usize = 4;
pub const QUIT: usize = 5;
pub const SWITCH: usize = 6;

fn set(dst: &mut [u16], s: &str) {
    for (out, ch) in dst.iter_mut().zip(s.encode_utf16()) {
        *out = ch;
    }
}
unsafe fn icon(pending: bool) -> HICON {
    let mut pixels = [0u32; 1024];
    for y in 0..32 {
        for x in 0..32 {
            let dx = (x as f32 - 15.5).abs();
            let dy = (y as f32 - 15.5).abs();
            if (dx - 9.).max(0.).powi(2) + (dy - 9.).max(0.).powi(2) > 46. {
                continue;
            }
            let fx = x as i32;
            let fy = y as i32;
            let bolt = if fy <= 17 {
                fx >= 19 - fy * 2 / 3 && fx <= 22 - fy / 4
            } else {
                fx >= 18 - fy / 5 && fx <= 34 - fy * 4 / 5
            };
            pixels[y * 32 + x] = if pending && x > 20 && y > 20 {
                0xffffac37
            } else if (4..=28).contains(&fy) && bolt {
                0xffddff80
            } else {
                0xff394dd1
            };
        }
    }
    CreateIcon(
        null_mut(),
        32,
        32,
        1,
        32,
        [0u8; 128].as_ptr(),
        pixels.as_ptr().cast(),
    )
}
pub struct Tray {
    hwnd: HWND,
    icons: [HICON; 2],
    pub pending: bool,
    preset: usize,
    registered: [bool; 3],
    pub taskbar: u32,
}
impl Tray {
    #[cfg(test)]
    pub fn offline(hwnd: HWND) -> Self {
        Self {
            hwnd,
            icons: [null_mut(); 2],
            pending: false,
            preset: 0,
            registered: [false; 3],
            taskbar: 0,
        }
    }
    pub unsafe fn new(hwnd: HWND) -> Self {
        let preset = settings()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|s| s.parse::<usize>().ok())
            .filter(|&p| p < KEYS.len())
            .unwrap_or(0);
        let mut tray = Self {
            hwnd,
            icons: [icon(false), icon(true)],
            pending: false,
            preset,
            registered: [false; 3],
            taskbar: RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()),
        };
        tray.refresh(NIM_ADD, "");
        tray.bind();
        tray
    }
    unsafe fn bind(&mut self) {
        for (i, slot) in self.registered.iter_mut().enumerate() {
            if *slot {
                UnregisterHotKey(self.hwnd, i as i32 + 1);
            }
            *slot = RegisterHotKey(
                self.hwnd,
                i as i32 + 1,
                MOD_CONTROL | MOD_ALT | MOD_NOREPEAT,
                KEYS[self.preset][i] as u32,
            ) != 0;
        }
    }
    pub unsafe fn cycle(&mut self) {
        self.preset = (self.preset + 1) % KEYS.len();
        self.bind();
        if let Some(path) = settings()
            && path
                .parent()
                .is_some_and(|p| std::fs::create_dir_all(p).is_ok())
        {
            let _ = std::fs::write(path, self.preset.to_string());
        }
        self.welcome();
    }
    pub unsafe fn welcome(&self) {
        let names = ["Quick", "Mark up", "After"];
        let mut tips = vec![];
        for (i, name) in names.iter().enumerate() {
            tips.push(format!(
                "{}   Ctrl+Alt+{}{}",
                name,
                KEYS[self.preset][i] as char,
                if self.registered[i] { "" } else { " (busy)" }
            ));
        }
        tips.push("Right-click the tray icon for options.".to_owned());
        self.notify(&tips.join("\n"));
    }
    pub unsafe fn notify(&self, s: &str) {
        self.refresh(NIM_MODIFY, s);
    }
    pub unsafe fn refresh(&self, mode: u32, s: &str) {
        if self.icons[0].is_null() {
            return;
        }
        let mut data = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: self.hwnd,
            uID: 1,
            uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
            uCallbackMessage: CALLBACK,
            hIcon: self.icons[self.pending as usize],
            ..Default::default()
        };
        set(
            &mut data.szTip,
            if self.pending {
                "FlashShot • Before ready"
            } else {
                "FlashShot • Click to capture"
            },
        );
        if !s.is_empty() {
            data.uFlags |= NIF_INFO;
            set(&mut data.szInfoTitle, "FlashShot");
            set(&mut data.szInfo, s);
            data.dwInfoFlags = NIIF_INFO;
        }
        Shell_NotifyIconW(mode, &data);
    }
    pub unsafe fn menu(&self) -> usize {
        let menu = CreatePopupMenu();
        for (i, name) in ["Quick copy", "Mark up", "Capture after"]
            .iter()
            .enumerate()
        {
            let title = format!(
                "{}\tCtrl+Alt+{}{}",
                name,
                KEYS[self.preset][i] as char,
                if self.registered[i] { "" } else { " (busy)" }
            );
            AppendMenuW(
                menu,
                if i == 2 && !self.pending {
                    MF_GRAYED
                } else {
                    MF_STRING
                },
                i + 1,
                wide(&title).as_ptr(),
            );
        }
        if self.pending {
            AppendMenuW(menu, MF_STRING, CLEAR, wide("Discard pair").as_ptr());
        }
        AppendMenuW(menu, MF_SEPARATOR, 0, null_mut());
        let next = KEYS[(self.preset + 1) % KEYS.len()]
            .map(|c| (c as char).to_string())
            .join(" / ");
        AppendMenuW(
            menu,
            MF_STRING,
            SWITCH,
            wide(&format!("Switch keys to Ctrl+Alt + {next}")).as_ptr(),
        );
        AppendMenuW(menu, MF_STRING, QUIT, wide("Quit FlashShot").as_ptr());
        let mut cursor = POINT::default();
        GetCursorPos(&mut cursor);
        SetForegroundWindow(self.hwnd);
        let id = TrackPopupMenu(
            menu,
            TPM_RETURNCMD | TPM_RIGHTBUTTON,
            cursor.x,
            cursor.y,
            0,
            self.hwnd,
            null_mut(),
        );
        DestroyMenu(menu);
        PostMessageW(self.hwnd, WM_NULL, 0, 0);
        id as usize
    }
}
fn settings() -> Option<std::path::PathBuf> {
    Some(
        std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA")?)
            .join("FlashShot")
            .join("keys.txt"),
    )
}
impl Drop for Tray {
    fn drop(&mut self) {
        unsafe {
            self.refresh(NIM_DELETE, "");
            for i in 1..=3 {
                UnregisterHotKey(self.hwnd, i);
            }
            for &icon in &self.icons {
                DestroyIcon(icon);
            }
        }
    }
}
