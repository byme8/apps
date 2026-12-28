use tauri::webview::NewWindowResponse;
use tauri::{
    AppHandle, LogicalPosition, LogicalSize, Manager, TitleBarStyle, Url, WebviewUrl,
    WebviewWindow, WebviewWindowBuilder,
};

#[cfg(all(debug_assertions, target_os = "macos"))]
use super::hidden;
use super::schemes::may_lead_to;
use super::side_by_side::{Place, screen, side_by_side};
use crate::desk::WindowName;
use crate::pages::serve::Shelf;

const LIGHTS: LogicalPosition<f64> = LogicalPosition { x: 16.0, y: 28.0 };

struct Shape {
    title: &'static str,
    size: (f64, f64),
    least: (f64, f64),
}

fn shape(name: WindowName) -> Shape {
    match name {
        WindowName::Main => Shape {
            title: "Harness",
            size: (1280.0, 800.0),
            least: (480.0, 360.0),
        },
        WindowName::Settings => Shape {
            title: "Harness Settings",
            size: (760.0, 560.0),
            least: (480.0, 360.0),
        },
        WindowName::Console => Shape {
            title: "Agent console",
            size: (460.0, 800.0),
            least: (400.0, 360.0),
        },
    }
}

fn beside_console(app: &AppHandle) -> Option<[Place; 2]> {
    let (console, main) = (shape(WindowName::Console), shape(WindowName::Main));
    let wanted = LogicalSize::new(main.size.0, main.size.1);
    screen(app).map(|screen| side_by_side(screen, console.size.0, wanted, main.least.0))
}

struct Plan {
    name: WindowName,
    place: Option<Place>,
    is_hidden: bool,
}

fn build(
    app: &AppHandle,
    plan: &Plan,
    may_go: impl Fn(&Url) -> bool + Send + 'static,
) -> tauri::Result<WebviewWindow> {
    let &Plan {
        name,
        place,
        is_hidden,
    } = plan;
    let Shape { title, size, least } = shape(name);
    let address = WebviewUrl::App(name.document().into());
    let window = WebviewWindowBuilder::new(app, name.label(), address)
        .title(title)
        .inner_size(size.0, size.1)
        .min_inner_size(least.0, least.1)
        .title_bar_style(TitleBarStyle::Overlay)
        .hidden_title(true)
        .traffic_light_position(LIGHTS)
        .incognito(true)
        .allow_link_preview(false)
        .on_navigation(may_go)
        .on_new_window(|_, _| NewWindowResponse::Deny);
    let window = match place {
        Some(Place { at, size }) => window
            .inner_size(size.width, size.height)
            .position(at.x, at.y),
        None => window.center(),
    };
    #[cfg(all(debug_assertions, target_os = "macos"))]
    if is_hidden {
        return hidden::kept_out_of_sight(window).build();
    }
    debug_assert!(!is_hidden);
    window.build()
}

pub fn main(
    app: &AppHandle,
    shelf: Shelf,
    has_console: bool,
    is_hidden: bool,
) -> tauri::Result<WebviewWindow> {
    let beside = has_console.then(|| beside_console(app)).flatten();
    let plan = Plan {
        name: WindowName::Main,
        place: beside.map(|[_, main]| main),
        is_hidden,
    };
    build(app, &plan, move |url| may_lead_to(url, &shelf))
}

fn build_further(app: &AppHandle, name: WindowName, is_hidden: bool) -> tauri::Result<()> {
    if app.get_webview_window(name.label()).is_some() {
        return Ok(());
    }
    let is_console = name == WindowName::Console;
    let beside = is_console.then(|| beside_console(app)).flatten();
    let plan = Plan {
        name,
        place: beside.map(|[console, _]| console),
        is_hidden,
    };
    let no_pages = Shelf::with_addresses(super::PAGES);
    build(app, &plan, move |url| may_lead_to(url, &no_pages))?;
    if is_console
        && !is_hidden
        && let Some(main) = app.get_webview_window(WindowName::Main.label())
    {
        main.set_focus()?;
    }
    Ok(())
}

pub fn further(app: &AppHandle, name: WindowName, is_hidden: bool) {
    let to_build = app.clone();
    let _ = app.run_on_main_thread(move || {
        if let Err(e) = build_further(&to_build, name, is_hidden) {
            eprintln!("the window {} did not open: {e}", name.label());
        }
    });
}
