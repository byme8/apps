mod actions;
mod answering;
pub mod by_hand;
pub mod composer;
mod context;
mod conversation;
mod copy;
mod draft;
mod empty;
mod folding;
mod messages;
mod model_picker;
mod opening;
mod options;
mod options_bar;
mod problem;
mod queueing;
mod runs;
mod shown;
mod switching;
mod view;

use std::path::PathBuf;

use gpui::{App, Bounds, Context, EventEmitter, FocusHandle, Focusable, Pixels};
use gpui::{Subscription, Window};
use ui_kit_gpui::text_field::TextFieldEvent;

use super::cite::Cite;
use super::requests::Requests;
use crate::harness::Harness;
use crate::server::command::Command;
use crate::server::connection::Connection;
use crate::server::event::{Event, OptionValue, Usage};
use crate::store::database::Conversations;
use crate::thread::message::{ImageFile, SendMode};
use crate::thread::opening::Picked;
use crate::thread::queue::Queue;
use crate::thread::state::State;
use crate::thread::unsent::Unsent;
use crate::thread::{Outcome, Thread, ThreadId};
use by_hand::ByHand;
use composer::Composer;
use conversation::Conversation;
use copy::OwnCopy;
use opening::Awaited;
use options_bar::OptionsBar;

pub struct PaneStart {
    pub id: ThreadId,
    pub harness: String,
    pub folder: PathBuf,
    pub options: Picked,
    pub conversations: Conversations,
    pub unsent: Unsent,
    pub images: PathBuf,
    pub has_console: bool,
}

pub enum PaneEvent {
    Shown,
    Woken,
    Changed,
    UnsentChanged,
    ImagesDone(Vec<ImageFile>),
    Prompted(String),
    TurnEnded,
    Titled(String),
    SessionChanged(String),
    OptionPicked { id: String, value: OptionValue },
    OptionsChanged,
    HarnessPicked { harness: String, picked: Picked },
    Offered,
    SendModePicked(SendMode),
    Retry,
    Remove,
    OpenSettings,
    PickFolder(Option<Bounds<Pixels>>),
}

pub struct Pane {
    pub(super) cite: Cite,
    pub(super) composer: Composer,
    pub(super) conversation: Conversation,
    pub(super) requests: Requests,
    hero: draft::Hero,
    thread: Thread,
    options: OptionsBar,
    folder: PathBuf,
    roots: Vec<PathBuf>,
    images: PathBuf,
    copy: OwnCopy,
    by_hand: Option<ByHand>,
    harness: Option<Harness>,
    connection: Option<Connection>,
    has_console: bool,
    asked: bool,
    awaited: Awaited,
    announced: (State, bool, Option<Usage>),
    _subscriptions: [Subscription; 3],
}

impl EventEmitter<PaneEvent> for Pane {}

impl Focusable for Pane {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        let answering = self.requests.focus_handle(cx);
        answering.unwrap_or_else(|| self.composer.focus_handle(cx))
    }
}

impl Pane {
    pub fn new(start: PaneStart, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let PaneStart {
            id,
            harness,
            folder,
            options,
            conversations,
            unsent,
            images,
            has_console,
        } = start;
        let mut thread = Thread::new(id);
        thread.belong_to(&harness);
        thread.wants(options);
        *thread.queue_mut() = Queue::kept(unsent.queue.clone(), unsent.ids.clone());
        let composer = Composer::new(unsent, window, cx);
        let queueing = cx.subscribe_in(composer.queue_list(), window, Self::queue_heard);
        let edits = cx.subscribe(composer.field(), |pane, _, event, cx| match event {
            TextFieldEvent::Submit => pane.send(cx),
            TextFieldEvent::Changed => {
                pane.unsent_changed(cx);
                if pane.composer.has_text(cx) {
                    pane.wake(cx);
                }
            }
            TextFieldEvent::Cancel => cx.notify(),
        });
        let announcing = cx.observe_self(Self::announce);
        if window.focused(cx).is_none() {
            window.focus(&composer.focus_handle(cx), cx);
        }
        let mut pane = Self {
            hero: draft::Hero::default(),
            cite: Cite::default(),
            composer,
            conversation: Conversation::new(),
            requests: Requests::default(),
            thread,
            options: OptionsBar::default(),
            roots: draft::roots(&folder),
            folder,
            images,
            copy: OwnCopy::new(conversations),
            by_hand: None,
            harness: None,
            connection: None,
            has_console,
            asked: false,
            awaited: Awaited::default(),
            announced: (State::Closed, false, None),
            _subscriptions: [edits, queueing, announcing],
        };
        pane.show_queue(cx);
        pane.read_copy(cx);
        pane
    }

    pub fn thread(&self) -> &Thread {
        &self.thread
    }

    pub fn unsent(&self, cx: &App) -> Unsent {
        let queue = self.thread.queue();
        let steered = self.thread.unsettled().map(|sent| sent.message.clone());
        let ids = self.thread.unsettled().map(|sent| Some(sent.uuid.clone()));
        Unsent {
            queue: steered.chain(queue.unsent()).collect(),
            ids: ids.chain(queue.ids()).collect(),
            ..self.composer.unsent(cx)
        }
    }

    pub fn set_send_mode(&mut self, mode: SendMode, cx: &mut Context<Self>) {
        self.thread.set_send_mode(mode);
        cx.notify();
    }

    pub fn apply(&mut self, event: Event, cx: &mut Context<Self>) {
        if !self.awaited.takes(&event) {
            return;
        }
        let steered = self.thread.unsettled().count();
        let was_preparing = self.thread.preparing().is_some();
        let was_closing = self.thread.is_closing();
        let outcomes = self.thread.apply(event);
        let has_closed = was_closing && !self.thread.is_closing();
        if has_closed {
            self.begin(cx);
        }
        if steered != self.thread.unsettled().count() {
            cx.emit(PaneEvent::UnsentChanged);
        }
        for outcome in outcomes {
            match outcome {
                Outcome::GiveBack(message) => self.give_back(message, cx),
                Outcome::TurnEnded => cx.emit(PaneEvent::TurnEnded),
                Outcome::Titled(title) => cx.emit(PaneEvent::Titled(title)),
                Outcome::SessionChanged(session) => cx.emit(PaneEvent::SessionChanged(session)),
                Outcome::OptionPicked { option: id, value } => {
                    cx.emit(PaneEvent::OptionPicked { id, value });
                }
                Outcome::OptionsChanged => cx.emit(PaneEvent::OptionsChanged),
                Outcome::OpenAnew => self.open_anew(cx),
                Outcome::LookUp { lookup, what } => self.look_up(lookup, what, cx),
                Outcome::Restore { option, value } => self.command(Command::SetOption {
                    thread: self.thread.id,
                    option,
                    value,
                }),
            }
        }
        if has_closed {
            self.save(cx);
        }
        if was_preparing && !self.thread.is_held() {
            self.stop_small();
        }
        if let Some(sent) = self.thread.release() {
            self.go(sent, cx);
        }
        self.keep_offer(cx);
        self.send_waiting(cx);
        self.go_on_by_hand(cx);
        cx.notify();
    }

    fn command(&self, command: Command) {
        if let Some(connection) = &self.connection {
            connection.send(command);
        }
    }

    fn announce(&mut self, cx: &mut Context<Self>) {
        let thread = &self.thread;
        let now = (thread.state().clone(), thread.is_busy(), thread.usage());
        if self.announced != now {
            self.announced = now;
            self.save(cx);
            cx.emit(PaneEvent::Changed);
        }
        self.save_soon(cx);
        self.queue_changed(cx);
    }
}
