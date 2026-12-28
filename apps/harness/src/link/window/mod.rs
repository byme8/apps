mod commands;
mod crash;
mod drops;
mod events;
mod helpers;
#[cfg(all(debug_assertions, target_os = "macos"))]
pub mod hidden;
mod host;
pub mod kept;
#[cfg(debug_assertions)]
mod live;
mod menu;
mod open;
mod schemes;
mod side_by_side;
#[cfg(target_os = "macos")]
mod stuck;
mod terminal;
mod upload;

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use flume::{Receiver, Sender};
use tauri::utils::config::{Csp, DisabledCspModificationKind};
use tauri::{App, AppHandle, Context, Manager, WebviewWindow, Wry};

use crate::args::Args;
use crate::desk::{self, Host, Note, WindowName, aside};
use crate::instance::Asked;
#[cfg(target_os = "macos")]
use crate::macos::{content_rules, quit_check};
use crate::pages::Served;
use crate::pages::pictures::Pictures;
use crate::pages::serve::Shelf;
use host::WindowHost;
use kept::AreKept;

const PICTURES: &str = "picture://localhost/";
const PAGES: &str = "page://localhost/";
#[cfg(target_os = "macos")]
const RULES_FOLDER: &str = "page-rules";
const LONGEST_LEAVE: Duration = Duration::from_secs(40);

type Desk = Sender<Note>;

fn name_of(window: &WebviewWindow) -> Option<WindowName> {
    WindowName::of_label(window.label())
}

fn keep_pages_from_connecting(window: &WebviewWindow, data: &Path, are_kept: AreKept) {
    #[cfg(target_os = "macos")]
    {
        let folder = data.join(RULES_FOLDER);
        let _ = std::fs::create_dir_all(&folder);
        let without_view = are_kept.clone();
        let asked = window.with_webview(move |view| {
            // SAFETY: Tauri hands out the live WKWebView on the main thread.
            let view = unsafe { objc2::rc::Retained::retain(view.inner().cast()) };
            if let Some(view) = view {
                content_rules::keep(view, &folder, are_kept);
            } else {
                are_kept.set(false);
            }
        });
        if asked.is_err() {
            without_view.set(false);
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (window, data);
        are_kept.set(true);
    }
}

fn follow_starts(desk: Desk, asked: Receiver<Asked>) {
    aside("harness-starts", move || {
        for asked in asked {
            if desk.send(Note::Started(asked)).is_err() {
                return;
            }
        }
    });
}

fn context() -> Context<Wry> {
    let mut context = tauri::generate_context!();
    let security = &mut context.config_mut().app.security;
    security.csp = Some(Csp::Policy(schemes::policy()));
    security.dangerous_disable_asset_csp_modification =
        DisabledCspModificationKind::List(vec!["style-src".into()]);
    context
}

fn host_of(app: &AppHandle, is_hidden: bool) -> Box<dyn Host> {
    let host = WindowHost {
        app: app.clone(),
        is_hidden,
    };
    #[cfg(all(debug_assertions, target_os = "macos"))]
    if is_hidden {
        return hidden::follow(app, host);
    }
    debug_assert!(!is_hidden);
    Box::new(host)
}

fn prepare(app: &mut App, is_hidden: bool) {
    #[cfg(all(debug_assertions, target_os = "macos"))]
    if is_hidden {
        app.set_activation_policy(tauri::ActivationPolicy::Prohibited);
    }
    debug_assert!(!is_hidden || cfg!(target_os = "macos"));
    #[cfg(target_os = "macos")]
    if let Err(problem) = quit_check::install() {
        panic!("Harness could not ask before a quit: {problem}");
    }
    #[cfg(not(all(debug_assertions, target_os = "macos")))]
    let _ = app;
}

pub fn run(mut args: Args, is_hidden: bool) {
    let shelf = Shelf::with_addresses(PAGES);
    let served = Served {
        shelf: shelf.clone(),
        pictures: Pictures::in_data(PICTURES, &args.data),
    };
    let are_kept = AreKept::default();
    let is_stuck = Arc::<AtomicBool>::default();
    let starts = args.hold.as_mut().and_then(|hold| hold.as_mut().ok());
    let starts = starts.and_then(|held| held.requests());
    let builder = schemes::register(tauri::Builder::default(), &served, are_kept.clone());
    let mut context = context();
    #[cfg(debug_assertions)]
    if let Some(folder) = args.live.clone() {
        live::read_from(&mut context, folder);
    }
    let mut app = builder
        .activate_ignoring_other_apps(!is_hidden)
        .menu(menu::build)
        .on_menu_event(events::chosen)
        .on_web_content_process_terminate(crash::follow(is_stuck.clone()))
        .invoke_handler(tauri::generate_handler![
            commands::subscribe,
            commands::intend,
            commands::drag,
            commands::zoom,
            upload::upload,
            terminal::watch_terminal,
        ])
        .setup(move |app| {
            let window = open::main(app.handle(), shelf, args.has_console, is_hidden)?;
            keep_pages_from_connecting(&window, &args.data, are_kept);
            #[cfg(debug_assertions)]
            if let Some(folder) = args.live.take() {
                live::follow(app.handle().clone(), folder);
            }
            let desk = desk::open(args, served, host_of(app.handle(), is_hidden));
            if let Some(starts) = starts {
                follow_starts(desk.clone(), starts);
            }
            #[cfg(target_os = "macos")]
            {
                quit_check::ask(desk.clone());
                stuck::watch(app.handle().clone(), is_stuck);
            }
            app.manage(desk);
            Ok(())
        })
        .build(context)
        .expect("the window of Harness opens");
    prepare(&mut app, is_hidden);
    app.run(events::heard);
}
