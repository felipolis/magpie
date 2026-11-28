//! The popup: the small window that lists the history.
//!
//! It opens next to the mouse pointer, kept inside the screen's work area,
//! and hides as soon as it loses focus, like a menu.

use tauri::{
    AppHandle, Emitter, Manager, PhysicalPosition, PhysicalRect, PhysicalSize, WebviewWindow,
    Window, WindowEvent,
};

use magpie_paste::PasteTarget;

use crate::events::POPUP_SHOWN;
use crate::state::PasteState;

/// Matches the window label in `tauri.conf.json`.
const LABEL: &str = "popup";
/// Space between the mouse pointer and the popup, in logical pixels.
const POINTER_GAP: f64 = 12.0;

pub(crate) fn show(app: &AppHandle) {
    if let Err(error) = try_show(app) {
        tracing::error!(%error, "the popup could not be shown");
    }
}

pub(crate) fn hide(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(LABEL)
        && let Err(error) = window.hide()
    {
        tracing::error!(%error, "the popup could not be hidden");
    }
}

pub(crate) fn toggle(app: &AppHandle) {
    let visible = app
        .get_webview_window(LABEL)
        .is_some_and(|window| window.is_visible().unwrap_or(false));
    if visible {
        hide(app);
    } else {
        show(app);
    }
}

/// Hides the popup when it loses focus or is asked to close, so it is ready
/// to show again instantly.
pub(crate) fn on_window_event(window: &Window, event: &WindowEvent) {
    if window.label() != LABEL {
        return;
    }
    match event {
        WindowEvent::Focused(false) => hide(window.app_handle()),
        WindowEvent::CloseRequested { api, .. } => {
            api.prevent_close();
            hide(window.app_handle());
        }
        _ => {}
    }
}

fn try_show(app: &AppHandle) -> tauri::Result<()> {
    let Some(window) = app.get_webview_window(LABEL) else {
        return Err(tauri::Error::WebviewNotFound);
    };
    // Remembered before the popup takes focus: afterwards, Magpie is the
    // application in front.
    app.state::<PasteState>().remember(PasteTarget::capture());
    move_next_to_pointer(app, &window)?;
    window.show()?;
    window.set_focus()?;
    window.emit(POPUP_SHOWN, ())
}

fn move_next_to_pointer(app: &AppHandle, window: &WebviewWindow) -> tauri::Result<()> {
    let pointer = app.cursor_position()?;
    let monitor = match app.monitor_from_point(pointer.x, pointer.y)? {
        Some(monitor) => Some(monitor),
        None => app.primary_monitor()?,
    };
    let Some(monitor) = monitor else {
        return window.center();
    };
    let gap = POINTER_GAP * monitor.scale_factor();
    let position = placement(pointer, window.outer_size()?, monitor.work_area(), gap);
    window.set_position(position)
}

/// Where the popup goes: below and to the right of the pointer, flipped to
/// the other side of an axis when it would leave the work area there, and
/// finally clamped inside the work area.
fn placement(
    pointer: PhysicalPosition<f64>,
    size: PhysicalSize<u32>,
    area: &PhysicalRect<i32, u32>,
    gap: f64,
) -> PhysicalPosition<i32> {
    let axis = |pointer: f64, extent: u32, start: i32, length: u32| -> i32 {
        let extent = f64::from(extent);
        let start = f64::from(start);
        let end = start + f64::from(length);
        let after = pointer + gap;
        let before = pointer - gap - extent;
        let preferred = if after + extent <= end { after } else { before };
        let clamped = preferred.min(end - extent).max(start);
        // Screen coordinates are far inside the i32 range.
        #[expect(clippy::cast_possible_truncation, reason = "rounded screen coordinate")]
        let rounded = clamped.round() as i32;
        rounded
    };
    PhysicalPosition::new(
        axis(pointer.x, size.width, area.position.x, area.size.width),
        axis(pointer.y, size.height, area.position.y, area.size.height),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const GAP: f64 = 10.0;

    fn area() -> PhysicalRect<i32, u32> {
        PhysicalRect {
            position: PhysicalPosition::new(0, 0),
            size: PhysicalSize::new(1_000, 800),
        }
    }

    fn place(x: f64, y: f64) -> (i32, i32) {
        let position = placement(
            PhysicalPosition::new(x, y),
            PhysicalSize::new(300, 200),
            &area(),
            GAP,
        );
        (position.x, position.y)
    }

    #[test]
    fn opens_below_and_right_of_the_pointer() {
        assert_eq!(place(100.0, 100.0), (110, 110));
    }

    #[test]
    fn flips_when_it_would_leave_the_work_area() {
        assert_eq!(place(950.0, 750.0), (640, 540));
    }

    #[test]
    fn stays_inside_the_work_area_when_neither_side_fits() {
        let position = placement(
            PhysicalPosition::new(500.0, 400.0),
            PhysicalSize::new(990, 790),
            &area(),
            GAP,
        );
        assert_eq!((position.x, position.y), (0, 0));
    }

    #[test]
    fn respects_work_areas_that_do_not_start_at_zero() {
        let second_screen = PhysicalRect {
            position: PhysicalPosition::new(-1_000, 0),
            size: PhysicalSize::new(1_000, 800),
        };
        let position = placement(
            PhysicalPosition::new(-50.0, 10.0),
            PhysicalSize::new(300, 200),
            &second_screen,
            GAP,
        );
        assert_eq!((position.x, position.y), (-360, 20));
    }
}
