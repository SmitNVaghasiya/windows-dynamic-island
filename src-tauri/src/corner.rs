//! Fork: a stack of notification cards in the top-right corner of the screen
//! (Claude Code requests, "done" alerts, mirrored notifications). The page is
//! `src/corner/CornerApp.tsx`; it reports its height and this keeps the
//! window that tall, pinned to the top-right of the work area (the screen
//! minus the taskbar), or hidden when there's nothing to show.

use tauri::{AppHandle, LogicalSize, Manager, PhysicalPosition, WebviewUrl, WebviewWindowBuilder};

pub const CORNER_LABEL: &str = "corner";
/// Logical px.
const WIDTH: f64 = 380.0;
const MARGIN: f64 = 12.0;

/// Created hidden at startup; shown once it has cards.
pub fn create(app: &AppHandle) -> tauri::Result<()> {
    WebviewWindowBuilder::new(app, CORNER_LABEL, WebviewUrl::App("index.html".into()))
        .title("Island for Windows — Notifications")
        .inner_size(WIDTH, 1.0)
        .decorations(false)
        .transparent(true)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(false)
        .shadow(false)
        .focused(false)
        .focusable(false)
        .visible(false)
        .additional_browser_args(crate::memory::BROWSER_ARGS)
        .build()?;
    Ok(())
}

/// The cards' height (logical px); 0 hides the window.
#[tauri::command]
pub fn corner_resize(app: AppHandle, height: f64) -> Result<(), String> {
    let win = app
        .get_webview_window(CORNER_LABEL)
        .ok_or("no corner window")?;
    if height <= 0.0 {
        return win.hide().map_err(|e| e.to_string());
    }
    let e = |e: tauri::Error| e.to_string();
    // The screen the island is on, else the primary one.
    let monitor = app
        .get_webview_window(crate::window::ISLAND_LABEL)
        .and_then(|w| w.current_monitor().ok().flatten())
        .or_else(|| win.primary_monitor().ok().flatten())
        .ok_or("no monitor")?;
    let scale = monitor.scale_factor();
    let area = monitor.work_area();
    let max_height = area.size.height as f64 / scale - 2.0 * MARGIN;
    win.set_size(LogicalSize::new(WIDTH, height.min(max_height)))
        .map_err(e)?;
    let (x, y) = top_right(
        (area.position.x, area.position.y),
        area.size.width,
        WIDTH,
        MARGIN,
        scale,
    );
    win.set_position(PhysicalPosition::new(x, y)).map_err(e)?;
    if !win.is_visible().map_err(e)? {
        win.show().map_err(e)?;
    }
    Ok(())
}

/// Lets the corner take the keyboard (typing a reply), or gives it back.
#[tauri::command]
pub fn corner_keyboard(app: AppHandle, take: bool) -> Result<(), String> {
    let win = app
        .get_webview_window(CORNER_LABEL)
        .ok_or("no corner window")?;
    win.set_focusable(take).map_err(|e| e.to_string())?;
    if take {
        win.set_focus().map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Physical top-left of a `width`-wide (logical) window in the top-right of
/// a work area at `origin` (physical), `area_width` physical px wide.
fn top_right(
    origin: (i32, i32),
    area_width: u32,
    width: f64,
    margin: f64,
    scale: f64,
) -> (i32, i32) {
    let right = origin.0 + area_width as i32;
    let x = right - ((width + margin) * scale).round() as i32;
    let y = origin.1 + (margin * scale).round() as i32;
    (x, y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn top_right_corner() {
        // 1920 wide at 100%: 1920 - 392.
        assert_eq!(top_right((0, 0), 1920, 380.0, 12.0, 1.0), (1528, 12));
        // 150% scaling, taskbar on top (work area starts at y = 72).
        assert_eq!(top_right((0, 72), 2880, 380.0, 12.0, 1.5), (2292, 90));
        // Second monitor to the left of the primary one.
        assert_eq!(top_right((-1920, 0), 1920, 380.0, 12.0, 1.0), (-392, 12));
    }
}
