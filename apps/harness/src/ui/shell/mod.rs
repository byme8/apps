mod agents;
mod connect;
mod dialogs;
mod empty;
mod group_notes;
mod idle;
mod listing;
pub(in crate::ui) mod narrow;
#[cfg(not(target_os = "macos"))]
mod no_quit_requests;
mod notes;
mod open;
mod pane_events;
mod placing;
#[cfg(test)]
mod probing;
mod quit;
mod removing;
mod route;
mod saving;
mod second_start;
mod settling;
mod sidebar_events;
mod starting;
mod switching;
mod threads;
mod title;
mod top_row;
mod view;
pub(in crate::ui) mod walking;

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Duration;

use gpui::{
    App, Context, Entity, EventEmitter, FocusHandle, Subscription, Task, Window, prelude::*,
};
use ui_kit_gpui::chrome::TitleBarState;
use ui_kit_gpui::frame;
use ui_kit_gpui::split::SplitState;

use super::details::{self, Details};
use super::pane::Pane;
use super::pane::by_hand::ByHand;
use super::sidebar::Sidebar;
use super::terminal::{self, TerminalPanel};
use super::{new_thread, sidebar};
use crate::args::{Args, ServerArgs};
use crate::harness::Harness;
use crate::harness::names::Names;
#[cfg(target_os = "macos")]
use crate::macos::quit_requests::QuitRequests;
use crate::server::ServerState;
use crate::server::command::Command;
use crate::server::connection::Connection;
use crate::server::manual::ManualEvent;
use crate::server::runtime::Survey;
use crate::store::Store;
use crate::store::record::Record;
use crate::thread::ThreadId;
use dialogs::Dialog;
use idle::IdleClock;
use narrow::ThreadsOver;
#[cfg(not(target_os = "macos"))]
use no_quit_requests::QuitRequests;
use notes::Notes;
pub use quit::Quit;
use title::Title;

const DEV_PROMPT: &str = "HARNESS_DEV_PROMPT";
const LIST_WAIT: Duration = Duration::from_millis(200);

pub struct Shell {
    pub(super) harnesses: Vec<Harness>,
    pub(super) survey: Survey,
    pub(super) server: ServerState,
    store: Store,
    notes: Notes,
    title: TitleBarState,
    head: Title,
    split: SplitState,
    sidebar: Entity<Sidebar>,
    threads_over: ThreadsOver,
    details: Entity<Details>,
    details_over: bool,
    pub(super) terminal: TerminalPanel,
    panes: HashMap<ThreadId, Entity<Pane>>,
    names: RefCell<Arc<Names>>,
    active: Option<ThreadId>,
    visited: Vec<ThreadId>,
    dialog: Option<Dialog>,
    idle: IdleClock,
    unsaved: HashSet<ThreadId>,
    saving: Option<Task<()>>,
    leaving: Option<Task<()>>,
    quit_requests: QuitRequests,
    focus: FocusHandle,
    connection: Option<Connection>,
    server_args: ServerArgs,
    dev_prompt: Option<String>,
    checking: bool,
    has_console: bool,
    link: Option<Task<()>>,
    _subscriptions: [Subscription; 6],
}

impl EventEmitter<ManualEvent> for Shell {}

pub fn bind_keys(cx: &mut App) {
    sidebar::keys::bind_keys(cx);
    walking::bind_keys(cx);
    narrow::bind_keys(cx);
    new_thread::bind_keys(cx);
    details::bind_keys(cx);
    super::pane::sub_agent::bind_keys(cx);
    terminal::bind_keys(cx);
    quit::bind_keys(cx);
    title::bind_keys(cx);
    super::group_notes::bind_keys(cx);
}

impl Shell {
    pub fn new(args: Args, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let Args {
            folder,
            data,
            server,
            has_console,
            hold,
        } = args;
        let mut store = Store::open(data, hold);
        let is_listed = store.wait_for_list(LIST_WAIT);
        let saved = store.saved();
        let split = view::split_state(saved.sidebar_width);
        let sidebar = cx.new(|cx| Sidebar::new(window, cx));
        let details = cx.new(|_| Details::default());
        let subscriptions = [
            frame::follow(window, cx),
            cx.subscribe_in(&sidebar, window, Self::sidebar_event),
            cx.subscribe_in(&details, window, Self::details_event),
            cx.observe_window_activation(window, Self::activation_changed),
            cx.on_app_quit(|shell, cx| {
                shell.leave(cx);
                async {}
            }),
            cx.on_release(Self::leave),
        ];
        let mut shell = Self {
            harnesses: Vec::new(),
            survey: Survey::default(),
            server: ServerState::Starting,
            store,
            notes: Notes::default(),
            title: TitleBarState::default(),
            head: Title::default(),
            split,
            sidebar,
            threads_over: ThreadsOver::new(cx),
            details,
            details_over: false,
            terminal: TerminalPanel::new(window, cx),
            panes: HashMap::new(),
            names: RefCell::default(),
            active: None,
            visited: Vec::new(),
            dialog: None,
            idle: IdleClock::default(),
            unsaved: HashSet::new(),
            saving: None,
            leaving: None,
            quit_requests: QuitRequests::open(),
            focus: cx.focus_handle(),
            connection: None,
            server_args: server,
            dev_prompt: std::env::var(DEV_PROMPT).ok(),
            checking: false,
            has_console,
            link: None,
            _subscriptions: subscriptions,
        };
        shell.guard_closing(window, cx);
        shell.follow_quit_requests(window, cx);
        shell.follow_troubles(cx);
        shell.connect(cx);
        if is_listed {
            shell.show_list(folder.as_deref(), window, cx);
        } else {
            shell.follow_list(folder, window, cx);
        }
        shell
    }

    pub fn active_thread(&self) -> Option<ThreadId> {
        self.active
    }

    pub fn active_pane(&self) -> Option<&Entity<Pane>> {
        self.panes.get(&self.active?)
    }

    pub fn record(&self, id: ThreadId) -> Option<&Record> {
        self.store.thread(id)
    }

    pub fn server_state(&self) -> &ServerState {
        &self.server
    }

    pub fn command(&self, command: Command) {
        if let Some(connection) = &self.connection {
            connection.send(command);
        }
    }

    pub fn takes_message(&self, cx: &App) -> bool {
        self.active_pane()
            .is_some_and(|pane| pane.read(cx).takes_message())
    }

    pub fn by_hand(&mut self, asked: ByHand, cx: &mut Context<Self>) {
        if let Some(pane) = self.active_pane().cloned() {
            pane.update(cx, |pane, cx| pane.by_hand(asked, cx));
        }
    }
}
