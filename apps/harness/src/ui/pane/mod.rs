mod actions;
mod answering;
mod applying;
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
mod replies;
mod runs;
mod shown;
pub mod sub_agent;
mod switching;
mod syncing;
mod view;

use std::path::PathBuf;
use std::sync::Arc;

use gpui::{App, Bounds, Context, EventEmitter, FocusHandle, Focusable, Pixels};
use gpui::{Subscription, Window};
use ui_kit_gpui::text_field::TextFieldEvent;

use super::cite::Cite;
use super::requests::Requests;
use crate::harness::Harness;
use crate::harness::names::Names;
use crate::server::command::Command;
use crate::server::connection::Connection;
use crate::server::event::OptionValue;
use crate::server::harness_call::HarnessCall;
use crate::store::database::Conversations;
use crate::store::record::{GroupRecord, NotesSeen};
use crate::thread::message::{ImageFile, SendMode};
use crate::thread::opening::Picked;
use crate::thread::queue::Queue;
use crate::thread::unsent::Unsent;
use crate::thread::{Thread, ThreadId};
pub use actions::Stopped;
use applying::Announced;
use by_hand::ByHand;
use composer::Composer;
use conversation::Conversation;
use copy::OwnCopy;
use opening::Awaited;
use options_bar::OptionsBar;
pub use queueing::Fate;

pub struct PaneStart {
    pub id: ThreadId,
    pub harness: String,
    pub folder: PathBuf,
    pub options: Picked,
    pub conversations: Conversations,
    pub unsent: Unsent,
    pub halted: bool,
    pub notes_seen: Option<NotesSeen>,
    pub group: Option<GroupRecord>,
    pub images: PathBuf,
    pub has_console: bool,
    pub opener: Opener,
    pub names: Arc<Names>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Opener {
    User,
    Agent,
}

pub enum PaneEvent {
    Shown,
    Woken,
    Changed,
    UnsentChanged,
    ImagesDone(Vec<ImageFile>),
    Prompted(String),
    Stirred,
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
    Halted(bool),
    NotesSeen(Option<NotesSeen>),
    HarnessCall { call: u64, what: HarnessCall },
    OpenThread(ThreadId),
}

pub struct Pane {
    pub(super) cite: Cite,
    pub(super) composer: Composer,
    pub(super) conversation: Conversation,
    pub(super) requests: Requests,
    pub(super) sub_agent: Option<sub_agent::View>,
    hero: draft::Hero,
    thread: Thread,
    options: OptionsBar,
    folder: PathBuf,
    roots: Vec<PathBuf>,
    images: PathBuf,
    copy: OwnCopy,
    halted: bool,
    by_hand: Option<ByHand>,
    harness: Option<Harness>,
    connection: Option<Connection>,
    has_console: bool,
    asked: bool,
    awaited: Awaited,
    announced: Announced,
    _subscriptions: [Subscription; 3],
}

impl EventEmitter<PaneEvent> for Pane {}

impl Focusable for Pane {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        if let Some(view) = &self.sub_agent {
            return view.focus.clone();
        }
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
            halted,
            notes_seen,
            group,
            images,
            has_console,
            opener,
            names,
        } = start;
        let mut thread = Thread::new(id);
        thread.know(names);
        thread.belong_to(&harness);
        thread.wants(options);
        thread.recall_notes(notes_seen);
        thread.heed_notes(group.as_ref());
        let queue = thread.queue_mut();
        *queue = Queue::kept(unsent.queue.clone(), unsent.ids.clone());
        if opener == Opener::Agent {
            queue.release();
        }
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
        if opener == Opener::User && window.focused(cx).is_none() {
            window.focus(&composer.focus_handle(cx), cx);
        }
        let mut pane = Self {
            hero: draft::Hero::default(),
            cite: Cite::default(),
            composer,
            conversation: Conversation::new(),
            requests: Requests::default(),
            sub_agent: None,
            thread,
            options: OptionsBar::default(),
            roots: draft::roots(&folder),
            folder,
            images,
            copy: OwnCopy::new(conversations),
            halted,
            by_hand: None,
            harness: None,
            connection: None,
            has_console,
            asked: false,
            awaited: Awaited::default(),
            announced: Announced::starting_with(notes_seen),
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
        let held = self.thread.held_agent_message();
        let steered = self.thread.unsettled().map(|sent| sent.message.clone());
        let ids = self.thread.unsettled().map(|sent| Some(sent.uuid.clone()));
        let messages = held.cloned().into_iter().chain(steered);
        let ids = held.map(|_| None).into_iter().chain(ids);
        Unsent {
            queue: messages.chain(queue.unsent()).collect(),
            ids: ids.chain(queue.ids()).collect(),
            ..self.composer.unsent(cx)
        }
    }

    pub fn is_untouched(&self, cx: &App) -> bool {
        self.unsent(cx).is_empty() && !self.is_adding()
    }

    pub fn set_send_mode(&mut self, mode: SendMode, cx: &mut Context<Self>) {
        self.thread.set_send_mode(mode);
        cx.notify();
    }

    fn command(&self, command: Command) {
        if let Some(connection) = &self.connection {
            connection.send(command);
        }
    }
}
