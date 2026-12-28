use tauri::menu::{
    AboutMetadata, Menu, MenuItem, MenuItemKind, PredefinedMenuItem as Usual, Submenu,
};
use tauri::{AppHandle, Wry};

const TITLE: &str = "Harness";

pub const QUIT: &str = "quit";
pub const SETTINGS: &str = "settings";
pub const CLOSE: &str = "close";

const QUIT_KEY: &str = "Cmd+Q";
const CLOSE_KEY: &str = "Cmd+W";
const CLOSE_TITLE: &str = "Close Window";
const SETTINGS_KEY: &str = "Cmd+,";

fn of_app(app: &AppHandle) -> tauri::Result<Submenu<Wry>> {
    let about = AboutMetadata {
        name: Some(TITLE.into()),
        version: Some(app.package_info().version.to_string()),
        ..AboutMetadata::default()
    };
    let named = |what: &str| format!("{what} {TITLE}");
    Submenu::with_items(
        app,
        TITLE,
        true,
        &[
            &Usual::about(app, Some(&named("About")), Some(about))?,
            &Usual::separator(app)?,
            &MenuItem::with_id(app, SETTINGS, "Settings\u{2026}", true, Some(SETTINGS_KEY))?,
            &Usual::separator(app)?,
            &Usual::services(app, None)?,
            &Usual::separator(app)?,
            &Usual::hide(app, Some(&named("Hide")))?,
            &Usual::hide_others(app, None)?,
            &Usual::show_all(app, None)?,
            &Usual::separator(app)?,
            &MenuItem::with_id(app, QUIT, named("Quit"), true, Some(QUIT_KEY))?,
        ],
    )
}

fn own_the_close(app: &AppHandle, menu: &Menu<Wry>) -> tauri::Result<()> {
    for top in menu.items()? {
        let MenuItemKind::Submenu(top) = top else {
            continue;
        };
        for (at, item) in top.items()?.iter().enumerate() {
            let MenuItemKind::Predefined(usual) = item else {
                continue;
            };
            if usual.text()?.replace('&', "") == CLOSE_TITLE {
                let own = MenuItem::with_id(app, CLOSE, CLOSE_TITLE, true, Some(CLOSE_KEY))?;
                top.remove_at(at)?;
                top.insert(&own, at)?;
            }
        }
    }
    Ok(())
}

pub fn build(app: &AppHandle) -> tauri::Result<Menu<Wry>> {
    let menu = Menu::default(app)?;
    if cfg!(target_os = "macos") {
        menu.remove_at(0)?;
        menu.prepend(&of_app(app)?)?;
        own_the_close(app, &menu)?;
    }
    Ok(menu)
}
