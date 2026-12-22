//! Mini window that always stays on top.

use tao::{
    dpi::{LogicalSize, PhysicalPosition, PhysicalSize},
    window::Window,
};

pub const MIN_SIZE: LogicalSize<f64> = LogicalSize::new(800.0, 560.0);
const PIP_SIZE: LogicalSize<f64> = LogicalSize::new(300.0, 230.0);
/// Distance from the corner of the mini window to the bottom right corner of the screen.
const PIP_OFFSET: (f64, f64) = (330.0, 340.0);

/// Size and position of the window before it became the mini window.
pub struct Saved {
    size: PhysicalSize<u32>,
    pos: Option<PhysicalPosition<i32>>,
    maximized: bool,
}

pub fn enter(window: &Window) -> Saved {
    let maximized = window.is_maximized();
    // Must come before reading the size, otherwise the maximized size would be saved.
    window.set_maximized(false);
    let saved = Saved {
        size: window.inner_size(),
        pos: window.outer_position().ok(),
        maximized,
    };
    window.set_min_inner_size(None::<LogicalSize<f64>>);
    window.set_inner_size(PIP_SIZE);
    window.set_always_on_top(true);
    if let Some(monitor) = window.current_monitor() {
        window.set_outer_position(corner(
            monitor.position(),
            monitor.size(),
            monitor.scale_factor(),
        ));
    }
    saved
}

pub fn leave(window: &Window, saved: &Saved) {
    window.set_always_on_top(false);
    window.set_min_inner_size(Some(MIN_SIZE));
    window.set_inner_size(saved.size);
    if let Some(pos) = saved.pos {
        window.set_outer_position(pos);
    }
    window.set_maximized(saved.maximized);
}

fn corner(
    origin: PhysicalPosition<i32>,
    size: PhysicalSize<u32>,
    scale: f64,
) -> PhysicalPosition<f64> {
    PhysicalPosition::new(
        f64::from(origin.x) + f64::from(size.width) - PIP_OFFSET.0 * scale,
        f64::from(origin.y) + f64::from(size.height) - PIP_OFFSET.1 * scale,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corner_follows_monitor_origin_and_scale() {
        let size = PhysicalSize::new(1920, 1080);
        assert_eq!(
            corner(PhysicalPosition::new(0, 0), size, 1.0),
            PhysicalPosition::new(1590.0, 740.0)
        );
        assert_eq!(
            corner(PhysicalPosition::new(-1920, 100), size, 2.0),
            PhysicalPosition::new(-660.0, 500.0)
        );
    }
}
