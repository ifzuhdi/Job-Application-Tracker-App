//! Opens the window where it was left and remembers where that is.

use std::sync::Mutex;

use tauri::{Manager, PhysicalPosition, PhysicalSize, WebviewWindow, Window, WindowEvent};
use tracker_store::{Area, Places, WindowPlace};

/// The window's last place while it was neither maximized nor minimized, kept so that
/// closing it maximized still remembers the size it goes back to.
pub struct Placed {
    places: Places,
    normal: Mutex<Option<WindowPlace>>,
}

/// Puts the window where it was left, or on four fifths of the main screen, then shows it.
pub fn open(window: &WebviewWindow, places: Places) {
    let place = places.window_place(&screens(window));
    let _ = window.set_size(PhysicalSize::new(place.width, place.height));
    let _ = window.set_position(PhysicalPosition::new(place.x, place.y));
    if place.maximized {
        let _ = window.maximize();
    }
    let _ = window.show();
    window.manage(Placed { places, normal: Mutex::new(Some(WindowPlace { maximized: false, ..place })) });
}

/// The main screen first, then the others.
fn screens(window: &WebviewWindow) -> Vec<Area> {
    let primary = window.primary_monitor().ok().flatten();
    let others = window.available_monitors().unwrap_or_default();
    primary
        .into_iter()
        .chain(others)
        .map(|screen| {
            let area = screen.work_area();
            Area { x: area.position.x, y: area.position.y, width: area.size.width, height: area.size.height }
        })
        .collect()
}

pub fn follow(window: &Window, event: &WindowEvent) {
    let Some(placed) = window.try_state::<Placed>() else { return };
    match event {
        WindowEvent::Moved(_) | WindowEvent::Resized(_) => {
            let unusual = window.is_maximized().unwrap_or(true) || window.is_minimized().unwrap_or(true);
            if let (false, Ok(position), Ok(size)) = (unusual, window.outer_position(), window.inner_size()) {
                let place = WindowPlace { x: position.x, y: position.y, width: size.width, height: size.height, maximized: false };
                *placed.normal.lock().unwrap_or_else(|e| e.into_inner()) = Some(place);
            }
        }
        WindowEvent::CloseRequested { .. } => {
            let normal = *placed.normal.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(place) = normal {
                let maximized = window.is_maximized().unwrap_or(false);
                // Not being able to remember the place is no reason to keep the window open.
                let _ = placed.places.remember_window(WindowPlace { maximized, ..place });
            }
        }
        _ => {}
    }
}
