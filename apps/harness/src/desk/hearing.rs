use std::path::PathBuf;

use super::talk::Talk;
use super::{Desk, QuitBy, WindowName};
use crate::link::intent::{Intent, PickedAnswer, Stage, Typed, TypedAnswer};
use crate::link::scope::Scope;
use crate::thread::ThreadId;

impl Desk {
    pub(super) fn intend(&mut self, window: WindowName, intent: Intent) {
        if window == WindowName::Main {
            self.intend_in_main(window, intent);
        } else {
            self.intend_in_further(window, intent);
        }
    }

    fn intend_in_main(&mut self, window: WindowName, intent: Intent) {
        match intent {
            _ if self.leaving.is_some() && !intent.is_heard_while_leaving() => {}
            Intent::Typed(typed) => self.typed(typed),
            Intent::Flushed { number, typed } => {
                if let Some(typed) = typed {
                    self.typed(typed);
                }
                self.flushed(window, number);
            }
            Intent::Send(typed) => self.sent(typed),
            Intent::Again => self.show_all_again(window),
            Intent::OpenLink { url } => self.follow_link(window, &url),
            Intent::CopyText { text } => self.host.copy(text),
            Intent::CheckLimits { is_asked } => self.check_limits(is_asked),
            Intent::OpenSettings => self.open_further(WindowName::Settings),
            Intent::CloseWindow => self.quit(QuitBy::User),
            Intent::Paste => self.host.paste(window),
            Intent::Quit => self.quit(QuitBy::User),
            Intent::New { folder } => self.new_thread(window, folder.map(PathBuf::from)),
            Intent::AddFolder => self.choose_folder(window),
            Intent::RemoveFolder { folder } => self.remove_folder(&PathBuf::from(folder)),
            Intent::Open { thread } => self.open(window, ThreadId(thread)),
            Intent::Walk { to } => self.walk(window, to),
            Intent::Toggle { section } => self.toggle(&section),
            Intent::Filter { folders } => self.filter(folders),
            Intent::Rename { thread } => self.ask_name(window, ThreadId(thread)),
            Intent::Remove { thread } => self.ask_to_remove(window, ThreadId(thread)),
            Intent::CopySession { thread } => self.copy_session(ThreadId(thread)),
            Intent::Name { dialog, text } => self.named(window, dialog, &text),
            Intent::Decide { dialog, choice } => self.decided(window, dialog, choice),
            Intent::Drawn { dialog } => self.dialog_drawn(window, dialog),
            Intent::HideNote => self.hide_note(),
            Intent::SidebarWidth { width } => {
                self.store
                    .change(|saved| saved.sidebar_width = Some(width as f32));
            }
            Intent::Compose { thread, act } => {
                self.intend_compose(window, ThreadId(thread), act);
            }
            intent => self.intend_for_stage(window, intent),
        }
    }

    fn intend_for_stage(&mut self, window: WindowName, intent: Intent) {
        match (intent.stage(), intent) {
            (Stage::Large, intent) => self.intend_large(window, intent),
            (Stage::Together, intent) => self.intend_together(window, intent),
            (Stage::Around, intent) => self.intend_around(window, intent),
            (_, Intent::Terminal { thread, act }) => {
                self.intend_terminal(window, ThreadId(thread), act);
            }
            (_, Intent::TerminalHeight { height }) => self.set_terminal_height(height),
            (Stage::Beside, _) => {}
            (Stage::Thread, intent) => self.intend_in_thread(intent),
        }
    }

    fn intend_in_thread(&mut self, intent: Intent) {
        match intent {
            Intent::Stop { thread } => self.stop(ThreadId(thread)),
            Intent::Retry { thread } => self.with_thread(ThreadId(thread), Talk::retry),
            Intent::PageMeasured {
                thread,
                entry,
                height,
            } => self.with_thread(ThreadId(thread), |talk| {
                talk.thread.page_measured(entry, height);
            }),
            Intent::Unfold { scope, entry } => {
                self.with_scope(&scope, |talk, of| talk.unfold_in(of, entry))
            }
            Intent::Fold { scope, entry } => {
                self.with_scope(&scope, |talk, of| talk.fold_in(of, entry))
            }
            Intent::Answer {
                thread,
                request,
                choice,
            } => self.with_thread(ThreadId(thread), |talk| talk.answer(request, &choice)),
            Intent::Pick(PickedAnswer {
                thread,
                request,
                question,
                choice,
            }) => self.with_thread(ThreadId(thread), |talk| {
                talk.pick(request, question, choice);
            }),
            Intent::TypeOther(TypedAnswer {
                thread,
                request,
                question,
                text,
            }) => self.with_thread(ThreadId(thread), |talk| {
                talk.type_other(request, question, &text);
            }),
            Intent::Reply { thread, request } => {
                self.with_thread(ThreadId(thread), |talk| talk.reply(request));
            }
            Intent::Decline { thread, request } => {
                self.with_thread(ThreadId(thread), |talk| talk.decline(request));
            }
            _ => {}
        }
    }

    fn typed(&mut self, typed: Typed) {
        let Typed {
            thread,
            composed,
            text,
        } = typed;
        if let Some(talk) = self.opened(ThreadId(thread)) {
            talk.typed(composed, text);
        }
    }

    fn sent(&mut self, typed: Typed) {
        let Typed {
            thread,
            composed,
            text,
        } = typed;
        let is_leaving = self.leaving.is_some();
        if let Some(talk) = self.opened(ThreadId(thread)) {
            if is_leaving {
                talk.keep_in_box(composed, text);
            } else {
                talk.send(composed, text);
            }
        }
    }

    fn stop(&mut self, thread: ThreadId) {
        self.give_up_pages_of(thread);
        self.with_thread(thread, Talk::stop_by_user);
    }

    fn copy_session(&self, thread: ThreadId) {
        let record = self.store.thread(thread);
        if let Some(session) = record.and_then(|record| record.session.clone()) {
            self.host.copy(session);
        }
    }

    pub(super) fn with_thread(&mut self, thread: ThreadId, act: impl FnOnce(&mut Talk)) {
        if let Some(talk) = self.talk_mut(thread) {
            act(talk);
        }
    }

    fn with_scope(&mut self, scope: &Scope, act: impl FnOnce(&mut Talk, Option<&str>)) {
        self.with_thread(ThreadId(scope.thread), |talk| {
            act(talk, scope.sub_agent.as_deref());
        });
    }
}
