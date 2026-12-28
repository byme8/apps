use tauri::{AppHandle, LogicalPosition, LogicalSize};

const GAP: f64 = 12.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub at: LogicalPosition<f64>,
    pub size: LogicalSize<f64>,
}

fn place(x: f64, y: f64, width: f64, height: f64) -> Place {
    Place {
        at: LogicalPosition::new(x, y),
        size: LogicalSize::new(width, height),
    }
}

pub fn screen(app: &AppHandle) -> Option<Place> {
    let monitor = app.primary_monitor().ok()??;
    let area = monitor.work_area();
    let scale = monitor.scale_factor();
    Some(Place {
        at: area.position.to_logical(scale),
        size: area.size.to_logical(scale),
    })
}

pub fn side_by_side(
    screen: Place,
    console: f64,
    main: LogicalSize<f64>,
    narrowest: f64,
) -> [Place; 2] {
    let width = (console + GAP + main.width).min(screen.size.width);
    let height = main.height.min(screen.size.height);
    let x = screen.at.x + (screen.size.width - width) / 2.0;
    let y = screen.at.y + (screen.size.height - height) / 2.0;
    let rest = (width - console - GAP).max(narrowest);
    [
        place(x, y, console, height),
        place(x + console + GAP, y, rest, height),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    const WANTED: LogicalSize<f64> = LogicalSize {
        width: 1280.0,
        height: 800.0,
    };

    fn on(screen: Place) -> [Place; 2] {
        side_by_side(screen, 460.0, WANTED, 480.0)
    }

    #[test]
    fn both_stand_in_the_middle_of_a_large_screen_and_are_as_high() {
        let both = on(place(0.0, 30.0, 2000.0, 1000.0));
        let console = place(124.0, 130.0, 460.0, 800.0);
        assert_eq!(both, [console, place(596.0, 130.0, 1280.0, 800.0)]);
    }

    #[test]
    fn harness_gives_way_on_a_small_screen_down_to_its_smallest_width() {
        let small = on(place(0.0, 25.0, 1440.0, 700.0));
        let console = place(0.0, 25.0, 460.0, 700.0);
        assert_eq!(small, [console, place(472.0, 25.0, 968.0, 700.0)]);

        let [_, main] = on(place(0.0, 0.0, 800.0, 600.0));
        assert_eq!(main, place(472.0, 0.0, 480.0, 600.0));
    }
}
