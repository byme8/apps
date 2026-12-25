mod connect;
mod dialogs;
mod idle;
mod listing;
#[cfg(not(target_os = "macos"))]
mod no_quit_requests;
mod notes;
mod pane_events;
mod quit;
mod route;
mod saving;
mod second_start;
mod sidebar_events;
mod starting;
mod switching;
mod tab_actions;
mod threads;
mod top_row;
mod view;

use std::collections::{HashMap, HashSet};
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
use super::tabs::Tabs;
use super::tabs::view::TabBar;
use super::terminal::{self, TerminalPanel};
use super::{new_thread, sidebar, tabs};
use crate::args::{Args, ServerArgs};
use crate::harness::Harness;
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
#[cfg(not(target_os = "macos"))]
use no_quit_requests::QuitRequests;
use notes::Notes;
pub use quit::Quit;

const DEV_PROMPT: &str = "HARNESS_DEV_PROMPT";
const LIST_WAIT: Duration = Duration::from_millis(200);

pub struct Shell {
    pub(super) harnesses: Vec<Harness>,
    pub(super) survey: Survey,
    pub(super) server: ServerState,
    store: Store,
    notes: Notes,
    title: TitleBarState,
    split: SplitState,
    sidebar: Entity<Sidebar>,
    bar: Entity<TabBar>,
    details: Entity<Details>,
    details_over: bool,
    pub(super) terminal: TerminalPanel,
    panes: HashMap<ThreadId, Entity<Pane>>,
    active: Option<ThreadId>,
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
    tabs::keys::bind_keys(cx);
    new_thread::bind_keys(cx);
    details::bind_keys(cx);
    terminal::bind_keys(cx);
    quit::bind_keys(cx);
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
        let tabs = Tabs::restored(&saved.tabs, saved.active_tab);
        let sidebar = cx.new(|cx| Sidebar::new(window, cx));
        let bar = cx.new(|_| TabBar::new(tabs));
        let subscriptions = [
            frame::follow(window, cx),
            cx.subscribe_in(&sidebar, window, Self::sidebar_event),
            cx.subscribe_in(&bar, window, Self::tabs_event),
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
            split,
            sidebar,
            bar,
            details: cx.new(|_| Details::default()),
            details_over: false,
            terminal: TerminalPanel::new(window, cx),
            panes: HashMap::new(),
            active: None,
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

    #[cfg(test)]
    pub fn settled(&self, cx: &App) -> bool {
        use crate::thread::state::State;

        let state = |pane: &Entity<Pane>| pane.read(cx).thread().state().clone();
        let rests = |pane: &Entity<Pane>| {
            let is_reading = pane.read(cx).is_reading();
            !is_reading && !matches!(state(pane), State::Loading | State::Working)
        };
        let has_failed = self
            .active_pane()
            .is_some_and(|pane| matches!(state(pane), State::Failed(_)));
        self.store.is_listed()
            && !self.details.read(cx).is_reading()
            && self.server != ServerState::Starting
            && self.panes.values().all(rests)
            && (self.prompted() || has_failed)
    }

    #[cfg(test)]
    pub fn flush_conversations(&self) {
        let longest = Duration::from_secs(5);
        assert!(self.store.conversations().flush(longest));
    }

    #[cfg(test)]
    pub fn pane_of(&self, thread: ThreadId) -> Option<&Entity<Pane>> {
        self.panes.get(&thread)
    }

    #[cfg(test)]
    pub fn stop_saving(&self) {
        self.store.stop_saving();
    }

    #[cfg(test)]
    pub fn conversations(&self) -> crate::store::database::Conversations {
        self.store.conversations().clone()
    }

    #[cfg(test)]
    pub fn is_listed(&self) -> bool {
        self.store.is_listed()
    }

    #[cfg(test)]
    pub fn prompted(&self) -> bool {
        self.dev_prompt.is_none()
    }
}
