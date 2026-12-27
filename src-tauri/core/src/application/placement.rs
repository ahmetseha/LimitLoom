//! Where the panel goes. All values are physical pixels of the virtual desktop, which
//! may be negative on monitors left of or above the main one.

const MARGIN_DIP: f64 = 12.0;
const MAX_HEIGHT_DIP: f64 = 600.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Rect {
    pub fn right(&self) -> f64 {
        self.x + self.width
    }

    pub fn bottom(&self) -> f64 {
        self.y + self.height
    }
}

/// `anchor` is the tray icon, or the corner of the work area if it is unknown.
/// The work area is the monitor without a permanently visible taskbar.
pub fn place_panel(
    anchor: Rect,
    monitor: Rect,
    work_area: Rect,
    scale: f64,
    width_dip: f64,
    height_dip: f64,
) -> Rect {
    let margin = MARGIN_DIP * scale;
    let width = (width_dip * scale).min(work_area.width - 2.0 * margin);
    let height = (height_dip.min(MAX_HEIGHT_DIP) * scale).min(work_area.height - 2.0 * margin);
    let center_x = anchor.x + anchor.width / 2.0;
    let center_y = anchor.y + anchor.height / 2.0;

    let (x, y) = if center_y >= work_area.bottom() {
        (center_x - width / 2.0, work_area.bottom())
    } else if center_y <= work_area.y {
        (center_x - width / 2.0, work_area.y)
    } else if center_x >= work_area.right() || center_x <= work_area.x {
        (center_x, center_y - height / 2.0)
    } else if work_area != monitor {
        // The icon is in the overflow area, which closes on its own. Sit at the taskbar
        // like for any other icon, so that the panel does not end up in mid-air.
        let taskbar_on_top = work_area.y > monitor.y;
        let edge = if taskbar_on_top {
            work_area.y
        } else {
            work_area.bottom()
        };
        (center_x - width / 2.0, edge)
    } else if anchor.y - height - margin >= work_area.y {
        // Automatically hidden taskbar: stay clear of the icon.
        (center_x - width / 2.0, anchor.y - height - margin)
    } else {
        (center_x - width / 2.0, anchor.bottom() + margin)
    };
    let clamp = |value: f64, start: f64, end: f64, size: f64| {
        value.min(end - margin - size).max(start + margin)
    };
    Rect {
        x: clamp(x, work_area.x, work_area.right(), width).round(),
        y: clamp(y, work_area.y, work_area.bottom(), height).round(),
        width: width.round(),
        height: height.round(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(x: f64, y: f64, width: f64, height: f64) -> Rect {
        Rect {
            x,
            y,
            width,
            height,
        }
    }

    fn inside(panel: Rect, area: Rect) -> bool {
        panel.x >= area.x
            && panel.y >= area.y
            && panel.right() <= area.right()
            && panel.bottom() <= area.bottom()
    }

    #[test]
    fn sits_above_a_bottom_taskbar() {
        let monitor = rect(0.0, 0.0, 1920.0, 1080.0);
        let area = rect(0.0, 0.0, 1920.0, 1032.0);
        let icon = rect(1700.0, 1040.0, 24.0, 24.0);
        let panel = place_panel(icon, monitor, area, 1.0, 384.0, 420.0);
        assert_eq!(panel, rect(1520.0, 600.0, 384.0, 420.0));
    }

    #[test]
    fn an_icon_in_the_overflow_area_does_not_lift_the_panel_off_the_taskbar() {
        let monitor = rect(0.0, 0.0, 1920.0, 1080.0);
        let below = rect(0.0, 0.0, 1920.0, 1032.0);
        for y in [940.0, 980.0] {
            let icon = rect(1780.0, y, 24.0, 24.0);
            let panel = place_panel(icon, monitor, below, 1.0, 384.0, 420.0);
            assert_eq!(panel, rect(1524.0, 600.0, 384.0, 420.0));
        }
        let above = rect(0.0, 48.0, 1920.0, 1032.0);
        let icon = rect(1780.0, 90.0, 24.0, 24.0);
        assert_eq!(place_panel(icon, monitor, above, 1.0, 384.0, 420.0).y, 60.0);
    }

    #[test]
    fn every_taskbar_edge_scale_and_monitor_keeps_the_panel_visible() {
        let areas = [
            rect(0.0, 0.0, 1920.0, 1032.0),
            rect(-2560.0, -300.0, 2560.0, 1380.0),
            rect(1920.0, 200.0, 1280.0, 672.0),
            rect(0.0, 0.0, 800.0, 380.0),
        ];
        for area in areas {
            for scale in [1.0, 1.25, 1.5, 2.0] {
                let (right, bottom) = (area.right(), area.bottom());
                for (x, y) in [
                    (right - 60.0, bottom + 10.0),
                    (area.x + 10.0, area.y - 40.0),
                    (area.x - 40.0, bottom - 80.0),
                    (right + 10.0, bottom - 80.0),
                    (right - 30.0, bottom - 30.0),
                    (area.x + 5.0, area.y + 5.0),
                ] {
                    let with_taskbar = rect(area.x, area.y, area.width, area.height + 48.0);
                    for monitor in [area, with_taskbar] {
                        let icon = rect(x, y, 24.0, 24.0);
                        let panel = place_panel(icon, monitor, area, scale, 384.0, 900.0);
                        assert!(inside(panel, area), "{panel:?} in {area:?} at {scale}");
                        assert!(panel.height <= 600.0 * scale);
                    }
                }
            }
        }
    }

    #[test]
    fn hidden_taskbar_does_not_cover_the_icon() {
        let area = rect(0.0, 0.0, 1920.0, 1080.0);
        let icon = rect(1700.0, 1046.0, 24.0, 24.0);
        assert!(place_panel(icon, area, area, 1.0, 384.0, 400.0).bottom() <= icon.y);
    }
}
