#![windows_subsystem = "windows"]
#![allow(unsafe_op_in_unsafe_fn)]
mod brand;
mod editor;
mod tray;
mod view;
mod win;
use editor::Editor;
use flashshot::{Image, Mark, Point, Rect, Tool};
use std::{cell::RefCell, mem::size_of, ptr::*, time::Instant};
use tray::*;
use win::*;
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    System::{LibraryLoader::*, RemoteDesktop::*, Threading::*},
    UI::{
        Controls::Dialogs::*,
        HiDpi::*,
        Input::KeyboardAndMouse::*,
        Shell::{NIM_ADD, NIM_MODIFY},
        WindowsAndMessaging::*,
    },
};

struct Pending {
    display: Display,
    r: Rect,
    first: Image,
    covers: Vec<Mark>,
    started: Instant,
}
struct Capture {
    display: Display,
    edit: Editor,
    dark: Image,
    buffer: Surface,
    after: bool,
    review: Option<Image>,
    stack: bool,
}
impl Capture {
    fn buttons(&self) -> Vec<(u8, &'static str, Rect)> {
        let (w, h, d) = (self.dark.w, self.dark.h, self.display.dpi);
        if self.review.is_some() {
            view::review_bar(w, h, d, self.stack)
        } else if let Some(r) = self.edit.region {
            view::tools(r, w, h, d, self.after)
        } else {
            vec![]
        }
    }
    fn button(&self, p: Point) -> Option<u8> {
        self.buttons().into_iter().find(|x| x.2.hit(p)).map(|x| x.0)
    }
    unsafe fn redraw(&self, dc: HDC) {
        view::paint(
            self.buffer.dc,
            &self.edit,
            &self.dark,
            self.review.as_ref(),
            &self.buttons(),
            self.display.dpi,
        );
        BitBlt(
            dc,
            0,
            0,
            self.dark.w,
            self.dark.h,
            self.buffer.dc,
            0,
            0,
            SRCCOPY,
        );
    }
}

struct App {
    hwnd: HWND,
    tray: Tray,
    capture: Option<Capture>,
    pending: Option<Pending>,
    previous: HWND,
}
impl App {
    unsafe fn finish(&mut self) {
        if self.capture.take().is_some() {
            ReleaseCapture();
            ShowWindow(self.hwnd, SW_HIDE);
            if !self.previous.is_null() {
                SetForegroundWindow(self.previous);
            }
        }
    }
    unsafe fn clear(&mut self) {
        self.pending = None;
        self.tray.pending = false;
        self.tray.refresh(NIM_MODIFY, "");
    }
    unsafe fn expire(&mut self) {
        if self
            .pending
            .as_ref()
            .is_some_and(|p| p.started.elapsed().as_secs() >= 600)
        {
            if self.capture.as_ref().is_some_and(|c| c.after) {
                self.finish();
            }
            self.clear();
        }
    }
    unsafe fn start(&mut self, kind: usize) {
        if self.capture.is_some() {
            return;
        }
        self.expire();
        let after = kind == AFTER;
        let mut p = POINT::default();
        if GetCursorPos(&mut p) == 0 {
            return;
        }
        let display = if after {
            let Some(old) = self.pending.as_ref() else {
                self.tray.notify("Choose Before in Mark up first.");
                return;
            };
            let a = old.display.area;
            if monitor((a.x, a.y)) != Some(old.display) {
                self.clear();
                self.tray
                    .notify("Display changed. Please capture Before again.");
                return;
            }
            old.display
        } else {
            let Some(m) = monitor((p.x, p.y)) else { return };
            m
        };
        let a = display.area;
        self.previous = GetForegroundWindow();
        let Some(frame) = grab(a) else {
            self.tray.notify("Unable to capture this display.");
            return;
        };
        let mut dark = frame.clone();
        for c in &mut dark.pixels {
            *c = (*c & 0xfefefe) >> 1;
        }
        let mut edit = Editor::new(frame, kind != QUICK);
        if after && let Some(old) = &self.pending {
            edit.region = Some(old.r);
            edit.marks = old.covers.clone();
        }
        let Some(buffer) = Surface::new(a.w, a.h) else {
            self.tray.notify("Insufficient graphics resources.");
            return;
        };
        self.capture = Some(Capture {
            display,
            edit,
            dark,
            buffer,
            after,
            review: None,
            stack: false,
        });
        SetWindowPos(self.hwnd, HWND_TOPMOST, a.x, a.y, a.w, a.h, SWP_SHOWWINDOW);
        SetForegroundWindow(self.hwnd);
        SetFocus(self.hwnd);
        SetCursor(LoadCursorW(null_mut(), IDC_CROSS));
        InvalidateRect(self.hwnd, null(), 0);
    }
    unsafe fn action(&mut self, key: u8) {
        if key == 27 {
            self.finish();
            return;
        }
        let Some(c) = self.capture.as_mut() else {
            return;
        };
        if c.edit.region.is_none() || c.edit.start.is_some() {
            return;
        }
        let reviewing = c.review.is_some();
        if reviewing && key == b'V' {
            c.review = None;
            return;
        }
        if reviewing && !matches!(key, b'L' | b'C' | b'S' | 13) {
            return;
        }
        match key {
            b'A' => c.edit.tool = Tool::Arrow,
            b'X' => c.edit.tool = Tool::Box,
            b'R' => c.edit.tool = Tool::Cover,
            b'Z' => c.edit.undo(),
            b'B' if !c.after => {
                let Some(first) = c.edit.output() else { return };
                let covers = c
                    .edit
                    .marks
                    .iter()
                    .copied()
                    .filter(|m| m.0 == Tool::Cover)
                    .collect();
                self.pending = Some(Pending {
                    display: c.display,
                    r: c.edit.region.unwrap(),
                    first,
                    covers,
                    started: Instant::now(),
                });
                self.finish();
                self.tray.pending = true;
                self.tray.notify(
                    "Before captured. Use Capture after within 10 minutes to review the same area.",
                );
            }
            b'L' | b'V' | b'C' | b'S' | 13 if c.after && (!reviewing || key == b'L') => {
                if key == b'L' {
                    c.stack = !c.stack
                }
                let Some(old) = &self.pending else { return };
                c.review = view::pair(&old.first, &c.edit.output().unwrap(), c.stack);
                if c.review.is_none() {
                    self.tray
                        .notify("This pair exceeds the image limit. Try a smaller selection.");
                }
            }
            b'C' | b'S' | 13 => {
                let after = c.after;
                let single;
                let out = if let Some(pair) = &c.review {
                    pair
                } else {
                    single = c.edit.output().unwrap();
                    &single
                };
                let success = if key == b'S' {
                    save(self.hwnd, out)
                } else {
                    clipboard(self.hwnd, out)
                };
                if success {
                    self.finish();
                    if after {
                        self.clear();
                    }
                } else if key != b'S' {
                    self.tray
                        .notify("Clipboard busy. Press Enter to retry or S to save.");
                }
            }
            _ => (),
        }
    }
    unsafe fn command(&mut self, id: usize) {
        match id {
            QUICK | EDIT | AFTER => self.start(id),
            CLEAR => {
                self.finish();
                self.clear();
            }
            SWITCH => self.tray.cycle(),
            QUIT => {
                self.finish();
                PostQuitMessage(0);
            }
            _ => (),
        }
    }
    unsafe fn message(&mut self, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
        let hwnd = self.hwnd;
        let point = ((l as i16) as i32, ((l >> 16) as i16) as i32);
        match msg {
            m if m != 0 && m == self.tray.taskbar => self.tray.refresh(NIM_ADD, ""),
            CALLBACK => match l as u32 {
                WM_LBUTTONUP => {
                    SetTimer(hwnd, 2, 180, None);
                }
                WM_RBUTTONUP => {
                    let id = self.tray.menu();
                    if (QUICK..=AFTER).contains(&id) {
                        SetTimer(hwnd, 10 + id, 210, None);
                    } else {
                        self.command(id)
                    }
                }
                _ => (),
            },
            WM_TIMER => match w {
                1 => self.expire(),
                99 => {
                    KillTimer(hwnd, 99);
                    self.finish();
                    self.clear();
                }
                2 => {
                    KillTimer(hwnd, w);
                    self.start(QUICK)
                }
                11..=13 => {
                    KillTimer(hwnd, w);
                    self.start(w - 10)
                }
                _ => (),
            },
            WM_HOTKEY => self.command(w),
            WM_CLOSE => {
                if self.capture.is_some() {
                    self.finish()
                } else {
                    PostQuitMessage(0)
                }
            }
            WM_DISPLAYCHANGE => {
                self.finish();
                self.clear();
            }
            WM_WTSSESSION_CHANGE if w == WTS_SESSION_LOCK as usize => {
                self.finish();
                self.clear();
            }
            WM_ERASEBKGND => return 1,
            WM_PAINT => {
                let mut ps = PAINTSTRUCT::default();
                let dc = BeginPaint(hwnd, &mut ps);
                if let Some(c) = &self.capture {
                    c.redraw(dc);
                }
                EndPaint(hwnd, &ps);
                return 0;
            }
            WM_MOUSEMOVE | WM_LBUTTONDOWN | WM_LBUTTONUP => {
                if let Some(c) = self.capture.as_mut() {
                    if msg == WM_LBUTTONDOWN {
                        if let Some(key) = c.button(point) {
                            self.action(key)
                        } else if c.review.is_none() {
                            c.edit.down(point);
                            if c.edit.start.is_some() {
                                SetCapture(hwnd);
                            }
                        }
                    } else if msg == WM_LBUTTONUP {
                        ReleaseCapture();
                        if c.edit.up(point, GetKeyState(VK_SHIFT as i32) < 0) {
                            self.action(b'C')
                        }
                    } else {
                        let changed =
                            c.edit.start.is_some() || c.button(c.edit.mouse) != c.button(point);
                        c.edit.mouse = point;
                        SetCursor(LoadCursorW(
                            null_mut(),
                            if c.button(point).is_some() {
                                IDC_HAND
                            } else {
                                IDC_CROSS
                            },
                        ));
                        if !changed {
                            return 0;
                        }
                    }
                }
            }
            WM_CAPTURECHANGED => {
                if let Some(c) = self.capture.as_mut() {
                    c.edit.start = None;
                }
            }
            WM_RBUTTONDOWN => self.finish(),
            WM_KEYDOWN if l & (1 << 30) == 0 => self.action(w as u8),
            _ => return DefWindowProcW(hwnd, msg, w, l),
        }
        if self.capture.is_some()
            && matches!(
                msg,
                WM_MOUSEMOVE | WM_LBUTTONDOWN | WM_LBUTTONUP | WM_KEYDOWN | WM_CAPTURECHANGED
            )
        {
            InvalidateRect(hwnd, null(), 0);
        }
        0
    }
}
unsafe fn error(msg: &str) {
    MessageBoxW(
        null_mut(),
        wide(msg).as_ptr(),
        wide("FlashShot").as_ptr(),
        MB_OK | MB_ICONERROR,
    );
}
unsafe fn save(hwnd: HWND, im: &Image) -> bool {
    use std::os::windows::ffi::OsStringExt;
    let mut path = vec![0u16; 32768];
    let name = wide("FlashShot.png");
    path[..name.len()].copy_from_slice(&name);
    let filter = wide("PNG image\0*.png\0");
    let ext = wide("png");
    let mut dlg = OPENFILENAMEW {
        lStructSize: size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: hwnd,
        lpstrFilter: filter.as_ptr(),
        lpstrFile: path.as_mut_ptr(),
        nMaxFile: path.len() as u32,
        lpstrDefExt: ext.as_ptr(),
        Flags: OFN_OVERWRITEPROMPT | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR,
        ..Default::default()
    };
    if GetSaveFileNameW(&mut dlg) == 0 {
        return false;
    }
    let end = path.iter().position(|&ch| ch == 0).unwrap_or(path.len());
    let filename = std::ffi::OsString::from_wide(&path[..end]);
    let mut encoded = vec![];
    if im.png(&mut encoded).is_err() || std::fs::write(filename, encoded).is_err() {
        error("Could not save PNG. Try a different destination.");
        return false;
    }
    true
}
thread_local! {static APP: RefCell<Option<App>>=const{RefCell::new(None)};}
// Modal Win32 calls can re-enter the window procedure. Only the outer
// dispatch may mutate the session. Defer lock and display-change notices.
unsafe extern "system" fn proc(hwnd: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    APP.with(|cell| {
        if let Ok(mut slot) = cell.try_borrow_mut() {
            if let Some(app) = slot.as_mut() {
                return app.message(m, w, l);
            }
        } else if matches!(m, WM_WTSSESSION_CHANGE | WM_DISPLAYCHANGE) {
            SetTimer(hwnd, 99, 100, None);
            return 0;
        }
        DefWindowProcW(hwnd, m, w, l)
    })
}
fn main() {
    unsafe { run() }
}
unsafe fn run() {
    SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    let class = wide("FlashShot.App.v1");
    let instance = GetModuleHandleW(null());
    let mutex = CreateMutexW(
        null(),
        0,
        wide("Local\\FlashShot.SingleInstance.v1").as_ptr(),
    );
    if mutex.is_null() {
        error("Unable to initialize FlashShot.");
        return;
    }
    if GetLastError() == ERROR_ALREADY_EXISTS {
        error("FlashShot is already running. Check the tray next to the clock.");
        CloseHandle(mutex);
        return;
    }
    let wc = WNDCLASSW {
        lpfnWndProc: Some(proc),
        hInstance: instance,
        lpszClassName: class.as_ptr(),
        hCursor: LoadCursorW(null_mut(), IDC_CROSS),
        ..Default::default()
    };
    RegisterClassW(&wc);
    let hwnd = CreateWindowExW(
        // Let the active overlay receive focus through the Windows task switcher.
        // The idle window stays hidden and has no taskbar entry.
        WS_EX_APPWINDOW | WS_EX_TOPMOST,
        class.as_ptr(),
        wide("FlashShot").as_ptr(),
        WS_POPUP,
        0,
        0,
        1,
        1,
        null_mut(),
        null_mut(),
        instance,
        null(),
    );
    if hwnd.is_null() {
        error("Could not create the screenshot window.");
        return;
    }
    let tray = Tray::new(hwnd);
    tray.welcome();
    APP.with(|a| {
        a.replace(Some(App {
            hwnd,
            tray,
            capture: None,
            pending: None,
            previous: null_mut(),
        }))
    });
    WTSRegisterSessionNotification(hwnd, 0);
    SetTimer(hwnd, 1, 10000, None);
    let mut msg = MSG::default();
    while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
        TranslateMessage(&msg);
        DispatchMessageW(&msg);
    }
    WTSUnRegisterSessionNotification(hwnd);
    APP.with(|a| a.replace(None));
    DestroyWindow(hwnd);
    CloseHandle(mutex);
}

#[cfg(test)]
mod smoke;
