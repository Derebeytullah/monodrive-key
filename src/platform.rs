//! Platform-specific bits: windowing backend and work-area placement.

use winit::dpi::PhysicalPosition;
use winit::window::Window;

/// Gap between the window and the screen edges, in logical pixels.
const MARGIN: f64 = 12.0;

/// Must run before any other thread is spawned.
pub fn prepare_env() {
    // Wayland does not let clients position their own windows, so run through
    // XWayland to be able to open in the bottom-right corner.
    #[cfg(target_os = "linux")]
    if std::env::var_os("WAYLAND_DISPLAY").is_some() && std::env::var_os("DISPLAY").is_some() {
        // SAFETY: called at the very start of main, before any threads exist.
        unsafe { std::env::remove_var("WAYLAND_DISPLAY") };
    }
}

/// Usable screen area (excluding taskbar where known) in physical pixels: `(x, y, w, h)`.
#[cfg(windows)]
fn work_area(_window: &Window) -> Option<(i32, i32, i32, i32)> {
    use windows_sys::Win32::Foundation::RECT;
    use windows_sys::Win32::UI::WindowsAndMessaging::{SPI_GETWORKAREA, SystemParametersInfoW};

    let mut r = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    // SAFETY: SPI_GETWORKAREA writes a RECT into the provided pointer.
    let ok = unsafe { SystemParametersInfoW(SPI_GETWORKAREA, 0, (&mut r as *mut RECT).cast(), 0) };
    (ok != 0).then(|| (r.left, r.top, r.right - r.left, r.bottom - r.top))
}

#[cfg(not(windows))]
fn work_area(window: &Window) -> Option<(i32, i32, i32, i32)> {
    let monitor = window.primary_monitor().or_else(|| window.current_monitor())?;
    let pos = monitor.position();
    let size = monitor.size();
    Some((pos.x, pos.y, size.width as i32, size.height as i32))
}

/// Moves the window to the bottom-right corner of the work area.
pub fn place_bottom_right(window: &Window) {
    let Some((x, y, w, h)) = work_area(window) else { return };
    let size = window.outer_size();
    let margin = (MARGIN * window.scale_factor()).round() as i32;
    let px = x + w - size.width as i32 - margin;
    let py = y + h - size.height as i32 - margin;
    window.set_outer_position(PhysicalPosition::new(px, py));
}
