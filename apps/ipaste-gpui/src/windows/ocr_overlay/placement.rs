//! GPUI 0.2.2 may use the DPI of the monitor on which the HWND was
//! initially created. Fit the *client area* to the frozen physical frame.
#[cfg(test)]
mod desktop_test;

use super::*;
use gpui::{AsyncApp, WindowHandle};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows_sys::Win32::{
    Foundation::{HWND, POINT, RECT},
    Graphics::Gdi::{
        ClientToScreen, GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONULL,
    },
    UI::Input::KeyboardAndMouse::{GetFocus, SetActiveWindow},
    UI::WindowsAndMessaging::{
        GetClientRect, GetCursorPos, GetForegroundWindow, GetWindowRect, IsWindowVisible,
        SetForegroundWindow, SetWindowPos, ShowWindow, HWND_TOPMOST, SWP_NOACTIVATE, SW_SHOWNA,
    },
};

fn window_handle(window: &Window) -> Option<HWND> {
    let RawWindowHandle::Win32(raw) = HasWindowHandle::window_handle(window).ok()?.as_raw() else {
        return None;
    };
    Some(raw.hwnd.get() as HWND)
}

fn client_area(hwnd: HWND) -> Option<RECT> {
    let mut client = RECT::default();
    let mut origin = POINT::default();
    // SAFETY: Both out parameters are initialized, owned by this call.
    if unsafe { GetClientRect(hwnd, &mut client) == 0 || ClientToScreen(hwnd, &mut origin) == 0 } {
        return None;
    }
    Some(RECT {
        left: origin.x,
        top: origin.y,
        right: origin.x.checked_add(client.right)?,
        bottom: origin.y.checked_add(client.bottom)?,
    })
}

fn matches(frame: OverlayGeometry, rect: RECT) -> bool {
    (rect.left, rect.top) == frame.origin
        && i64::from(rect.right) - i64::from(rect.left) == i64::from(frame.size.0)
        && i64::from(rect.bottom) - i64::from(rect.top) == i64::from(frame.size.1)
}

fn focus_index(mut frames: impl Iterator<Item = OverlayGeometry>, cursor: Option<POINT>) -> usize {
    // Cursor and frozen bounds are both physical. Use half-open edges even
    // where two displays with different scale factors meet at zero.
    cursor
        .and_then(|point| {
            frames.position(|frame| {
                let x = i64::from(point.x) - i64::from(frame.origin.0);
                let y = i64::from(point.y) - i64::from(frame.origin.1);
                (0..i64::from(frame.size.0)).contains(&x)
                    && (0..i64::from(frame.size.1)).contains(&y)
            })
        })
        .unwrap_or(0)
}

fn aligned(hwnd: HWND, frame: OverlayGeometry) -> bool {
    let mut info = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    // SAFETY: The handle comes from the current GPUI window. Re-read the
    // monitor rect so an unplugged or rearranged display cannot be selected.
    unsafe {
        let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONULL);
        !monitor.is_null()
            && GetMonitorInfoW(monitor, &mut info) != 0
            && matches(frame, info.rcMonitor)
            && client_area(hwnd).is_some_and(|client| matches(frame, client))
    }
}

fn placement(frame: OverlayGeometry, outer: RECT, client: RECT) -> Option<[i32; 4]> {
    let x = i64::from(frame.origin.0) + i64::from(outer.left) - i64::from(client.left);
    let y = i64::from(frame.origin.1) + i64::from(outer.top) - i64::from(client.top);
    let width = i64::from(frame.size.0) + i64::from(outer.right)
        - i64::from(outer.left)
        - (i64::from(client.right) - i64::from(client.left));
    let height = i64::from(frame.size.1) + i64::from(outer.bottom)
        - i64::from(outer.top)
        - (i64::from(client.bottom) - i64::from(client.top));
    if width <= 0 || height <= 0 {
        return None;
    }
    Some([
        x.try_into().ok()?,
        y.try_into().ok()?,
        width.try_into().ok()?,
        height.try_into().ok()?,
    ])
}

impl OcrOverlayWindow {
    pub(crate) fn present_all(
        pending: Vec<(WindowHandle<Self>, OverlayGeometry, Arc<RenderImage>)>,
        cx: &mut AsyncApp,
    ) -> bool {
        for (handle, geometry, image) in &pending {
            if !Self::present(*handle, *geometry, image.clone(), cx) {
                return false;
            }
        }
        // ShowWindow dispatches WM_SHOWWINDOW synchronously. Release GPUI's
        // borrow first and don't activate each monitor in enumeration order.
        for (handle, _, _) in &pending {
            let Ok(Some(hwnd)) = handle.update(cx, |_, window, _| window_handle(window)) else {
                return false;
            };
            // SAFETY: Reacquired on the owning thread with no intervening yield.
            unsafe {
                ShowWindow(hwnd, SW_SHOWNA);
                if IsWindowVisible(hwnd) == 0 {
                    return false;
                }
            }
        }
        let mut point = POINT::default();
        // SAFETY: GetCursorPos only writes to this stack value.
        let cursor = (unsafe { GetCursorPos(&mut point) } != 0).then_some(point);
        let index = focus_index(pending.iter().map(|(_, frame, _)| *frame), cursor);
        let Some((target, _, _)) = pending.get(index) else {
            return false;
        };
        let Ok(Some(hwnd)) = target.update(cx, |_, window, _| window_handle(window)) else {
            return false;
        };
        // SAFETY: Only activate this UI thread's own live overlay. GPUI's
        // activate_window would reapply the original uncalibrated bounds.
        // Don't retry a refused foreground request over another application.
        unsafe {
            if SetForegroundWindow(hwnd) == 0 && GetForegroundWindow().is_null() {
                SetActiveWindow(hwnd);
            }
        }
        true
    }

    fn present(
        handle: WindowHandle<Self>,
        frame: OverlayGeometry,
        image: Arc<RenderImage>,
        cx: &mut AsyncApp,
    ) -> bool {
        // WM_DPICHANGED can alter the requested size during the first move.
        // Reacquire a live handle for each pass and never hold an App borrow
        // across SetWindowPos, which synchronously dispatches resize events.
        for _ in 0..2 {
            let Ok(Some(hwnd)) = handle.update(cx, |_, window, _| window_handle(window)) else {
                return false;
            };
            let mut outer = RECT::default();
            let Some(client) = client_area(hwnd) else {
                return false;
            };
            // SAFETY: The HWND belongs to this thread and there is no yield
            // between acquiring the window, reading bounds and positioning.
            if unsafe { GetWindowRect(hwnd, &mut outer) } == 0 {
                return false;
            }
            let Some([x, y, width, height]) = placement(frame, outer, client) else {
                return false;
            };
            if unsafe { SetWindowPos(hwnd, HWND_TOPMOST, x, y, width, height, SWP_NOACTIVATE) } == 0
            {
                return false;
            }
            if aligned(hwnd, frame) {
                return handle
                    .update(cx, |view, window, cx| {
                        view.native_placed = true;
                        if !view.layout_matches(window) {
                            return false;
                        }
                        view.frame = Some(image);
                        // Install hitboxes at the calibrated size before input
                        // can arrive, even if the hidden window never painted.
                        window.defer(cx, |window, cx| window.draw(cx).clear());
                        true
                    })
                    .unwrap_or(false);
            }
        }
        false
    }

    pub(super) fn has_input_focus(window: &Window) -> bool {
        // SAFETY: Query only the UI thread's own input focus. During activation
        // Windows can briefly have no foreground HWND. Never override a known
        // foreground window on another monitor or in another application.
        window_handle(window).is_some_and(|hwnd| unsafe {
            let foreground = GetForegroundWindow();
            foreground == hwnd || (foreground.is_null() && GetFocus() == hwnd)
        })
    }

    pub(super) fn still_aligned(&self, window: &Window) -> bool {
        !self.native_placed
            || self
                .geometry
                .is_some_and(|frame| window_handle(window).is_some_and(|hwnd| aligned(hwnd, frame)))
    }
}

#[test]
fn focus_follows_physical_cursor_across_mixed_dpi_monitors() {
    let left = OverlayGeometry {
        origin: (-2560, -240),
        size: (2560, 1440),
        scale: 1.5,
    };
    let right = OverlayGeometry {
        origin: (0, 0),
        size: (1920, 1080),
        scale: 1.0,
    };
    let choose = |cursor| focus_index([right, left].into_iter(), cursor);
    assert_eq!(choose(Some(POINT { x: -2560, y: -240 })), 1);
    assert_eq!(choose(Some(POINT { x: -1, y: 1199 })), 1);
    assert_eq!(choose(Some(POINT { x: -1, y: 1200 })), 0);
    assert_eq!(choose(Some(POINT { x: 0, y: 0 })), 0);
    assert_eq!(choose(None), 0);
    assert_eq!(
        focus_index([left, right].into_iter(), Some(POINT { x: 0, y: 0 })),
        1
    );
}

#[test]
fn secondary_monitor_placement_accounts_for_negative_origin_and_changed_borders() {
    let frame = OverlayGeometry {
        origin: (-2560, -240),
        size: (2560, 1440),
        scale: 1.5,
    };
    let outer = RECT {
        left: 100,
        top: 200,
        right: 1116,
        bottom: 1024,
    };
    let client = RECT {
        left: 108,
        top: 216,
        right: 1108,
        bottom: 1016,
    };
    assert_eq!(
        placement(frame, outer, client),
        Some([-2568, -256, 2576, 1464])
    );
    assert_eq!(
        placement(frame, client, client),
        Some([-2560, -240, 2560, 1440])
    );
    let expected = RECT {
        left: -2560,
        top: -240,
        right: 0,
        bottom: 1200,
    };
    assert!(matches(frame, expected));
    assert!(!matches(
        frame,
        RECT {
            left: -2559,
            ..expected
        }
    ));
}
