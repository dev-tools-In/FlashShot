use super::*;
#[test]
fn hidden_window_compares_masked_regions_and_handles_lock() {
    unsafe {
        // This HWND never becomes visible. Only draw on memory DCs, never the user's screen.
        let class = wide("FlashShot.OffscreenTest");
        let module = GetModuleHandleW(null());
        let wc = WNDCLASSW {
            lpfnWndProc: Some(proc),
            hInstance: module,
            lpszClassName: class.as_ptr(),
            ..Default::default()
        };
        assert_ne!(RegisterClassW(&wc), 0);
        let hwnd = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            class.as_ptr(),
            class.as_ptr(),
            WS_POPUP,
            0,
            0,
            800,
            600,
            null_mut(),
            null_mut(),
            module,
            null(),
        );
        assert!(!hwnd.is_null());
        let mut display = monitor((0, 0)).unwrap();
        display.area = Rect {
            x: 0,
            y: 0,
            w: 800,
            h: 600,
        };
        display.dpi = 96;
        let capture = |after: bool| {
            let frame = Image::blank(800, 600, if after { 0xabc123 } else { 0x224466 }).unwrap();
            Capture {
                display,
                edit: Editor::new(frame, true),
                dark: Image::blank(800, 600, 0).unwrap(),
                buffer: Surface::new(800, 600).unwrap(),
                after,
                review: None,
                stack: false,
            }
        };
        APP.with(|a| {
            a.replace(Some(App {
                hwnd,
                tray: Tray::offline(hwnd),
                capture: Some(capture(false)),
                pending: None,
                previous: null_mut(),
            }))
        });
        let drag = |x: isize, y: isize, u: isize, v: isize| {
            SendMessageW(hwnd, WM_LBUTTONDOWN, 0, (y << 16) | x);
            SendMessageW(hwnd, WM_MOUSEMOVE, 0, (v << 16) | u);
            SendMessageW(hwnd, WM_LBUTTONUP, 0, (v << 16) | u);
        };
        let key = |c: u8| SendMessageW(hwnd, WM_KEYDOWN, c as usize, 0);
        drag(100, 100, 400, 300);
        key(b'R');
        drag(101, 101, 120, 120);
        key(b'B');
        APP.with(|cell| {
            let mut slot = cell.borrow_mut();
            let app = slot.as_mut().unwrap();
            assert!(app.capture.is_none());
            let old = app.pending.as_ref().unwrap();
            assert_eq!(old.first.pixels[301], 0x161923);
            let mut new = capture(true);
            new.edit.region = Some(old.r);
            new.edit.marks = old.covers.clone();
            app.capture = Some(new);
        });
        key(13);
        APP.with(|cell| {
            let app = cell.borrow();
            let c = app.as_ref().unwrap().capture.as_ref().unwrap();
            let pair = c.review.as_ref().unwrap();
            assert_eq!(
                pair.pixels.iter().filter(|p| **p == 0x161923).count(),
                2 * 19 * 19
            );
            let target = Surface::new(800, 600).unwrap();
            c.redraw(target.dc);
            let frame = target.image(Image::blank(800, 600, 0).unwrap());
            assert!(frame.pixels.contains(&0xabc123));
            assert!(frame.pixels.contains(&0x224466));
        });
        key(b'L');
        key(b'V');
        key(27);
        APP.with(|cell| assert!(cell.borrow().as_ref().unwrap().pending.is_some()));
        SendMessageW(hwnd, WM_WTSSESSION_CHANGE, WTS_SESSION_LOCK as usize, 0);
        let app = APP.with(|a| a.replace(None)).unwrap();
        assert!(app.pending.is_none());
        drop(app);
        DestroyWindow(hwnd);
        UnregisterClassW(class.as_ptr(), module);
    }
}
