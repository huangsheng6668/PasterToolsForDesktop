//! Windows-only opt-in smoke test. No desktop pixels, clipboard, hotkeys or
//! foreground activation. Each window stays hidden throughout the test.
use super::*;
use std::{cell::Cell, ptr};
use windows_sys::Win32::{
    Foundation::LPARAM,
    Graphics::Gdi::{EnumDisplayMonitors, HDC, HMONITOR},
};

#[test]
#[ignore = "requires a Windows desktop and GPUI renderer"]
fn hidden_native_overlay_fits_each_monitor_without_activation() {
    unsafe extern "system" fn record(_: HMONITOR, _: HDC, rect: *mut RECT, data: LPARAM) -> i32 {
        // SAFETY: EnumDisplayMonitors calls synchronously with a valid rect
        // and the address of our Vec, never retained by the callback.
        unsafe { (*(data as *mut Vec<RECT>)).push(*rect) };
        1
    }
    let verified = Rc::new(Cell::new(0));
    let count = verified.clone();
    let expected = Rc::new(Cell::new(0));
    let total = expected.clone();
    gpui::Application::new().run(move |app| {
        let mut rects = Vec::<RECT>::new();
        let data = (&mut rects as *mut Vec<RECT>) as LPARAM;
        // SAFETY: The vector lives for the entire synchronous enumeration.
        assert_ne!(
            unsafe { EnumDisplayMonitors(ptr::null_mut(), ptr::null(), Some(record), data) },
            0
        );
        let displays = app.displays();
        assert_eq!(displays.len(), rects.len());
        total.set(displays.len());
        let mut windows = Vec::new();
        for (display, rect) in displays.into_iter().zip(rects) {
            let size = (
                (rect.right - rect.left) as u32,
                (rect.bottom - rect.top) as u32,
            );
            let bounds = display.bounds();
            let geometry = OverlayGeometry {
                origin: (rect.left, rect.top),
                size,
                scale: f64::from(size.0) / f64::from(f32::from(bounds.size.width)),
            };
            let handle = crate::app::open_overlay_window(
                app,
                bounds,
                Some(display.id()),
                None,
                Rc::new(|_| {}),
            )
            .expect("open hidden overlay");
            handle
                .update(app, |view, _, _| view.geometry = Some(geometry))
                .unwrap();
            windows.push((handle, geometry));
        }
        app.spawn(async move |cx| {
            for (handle, geometry) in windows {
                let (w, h) = geometry.size;
                let image = Arc::new(RenderImage::new(smallvec::smallvec![image::Frame::new(
                    image::RgbaImage::new(w, h)
                )]));
                let placed = OcrOverlayWindow::present(handle, geometry, image, cx);
                let ok = handle
                    .update(cx, |view, window, _| {
                        let hidden = window_handle(window).is_some_and(|hwnd| {
                            // SAFETY: Query only the current, still-live test HWND.
                            unsafe { IsWindowVisible(hwnd) == 0 }
                        });
                        let ok = hidden
                            && !window.is_window_active()
                            && !view.accepts_input(window)
                            && view.layout_matches(window);
                        window.remove_window();
                        ok
                    })
                    .unwrap_or(false);
                if placed && ok {
                    count.set(count.get() + 1);
                }
            }
            let _ = cx.update(|app| app.quit());
        })
        .detach();
    });
    assert!(expected.get() > 0);
    eprintln!(
        "hidden overlay placement: {}/{} displays",
        verified.get(),
        expected.get()
    );
    assert_eq!(verified.get(), expected.get());
}
