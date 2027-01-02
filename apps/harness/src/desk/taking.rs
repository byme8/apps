use super::talk::Talk;
use super::timers::Purpose;
use super::{Desk, Note};

impl Desk {
    pub(super) fn take(&mut self, note: Note) {
        match note {
            Note::Intent { window, intent } => self.intend(window, intent),
            Note::Subscribe { window, send } => self.subscribed(window, send),
            Note::Active { window, is_active } => self.activated(window, is_active),
            Note::Crashed { window, times } => self.crashed(window, times),
            Note::FolderChosen { window, folder } => self.folder_chosen(window, folder),
            Note::Started(asked) => self.started(asked),
            Note::Quit { by } => self.quit(by),
            Note::QuitAnswered { asked, may_quit } => self.quit_answered(asked, may_quit),
            Note::Server { run, event } => {
                if run == self.run {
                    self.route(event);
                }
            }
            Note::Surveyed(survey) => self.start_server(survey),
            Note::Listed(saved) => self.listed(saved),
            Note::Kept { thread, kept } => self.kept(thread, *kept),
            Note::LastWords { thread, words } => self.words_read(thread, words),
            Note::ToSort {
                thread,
                number,
                entries,
            } => self.read_to_sort(thread, number, entries),
            Note::Offer {
                thread,
                harness,
                offer,
            } => self.with_thread(thread, |talk| talk.expect(&harness, offer)),
            Note::Packed {
                thread,
                key,
                packed,
            } => self.packed((thread, key), packed),
            Note::Compared {
                thread,
                sub_agent,
                compared,
            } => self.with_thread(thread, |talk| {
                talk.compared_in(sub_agent.as_deref(), compared);
            }),
            Note::Troubled => self.troubled(),
            Note::Leave(left) => self.leave(left),
            Note::Closed { window } => self.closed(window),
            note => self.take_of_stage(note),
        }
    }

    fn take_of_stage(&mut self, note: Note) {
        match note {
            Note::Bytes {
                window,
                thread,
                number,
                bytes,
            } => self.bytes_came(window, (thread, number), bytes),
            Note::Added {
                thread,
                source,
                added,
            } => self.images_added(thread, source, added),
            Note::Copied { thread, files } => self.files_copied(thread, files),
            Note::Dragged { window, moved } => self.dragged(window, moved),
            Note::FilesRead {
                thread,
                folder,
                listing,
            } => self.with_thread(thread, |talk| talk.files_read(&folder, listing)),
            Note::Found { thread, found } => {
                self.with_thread(thread, |talk| talk.files_found(found));
            }
            Note::Large {
                window,
                number,
                seen,
            } => self.large_seen(window, number, seen),
            Note::SidePanel(heard) => self.side_panel_heard(heard),
            Note::Looked { caller, what } => self.looked(caller, *what),
            Note::SearchOn { thread, lookup } => {
                self.with_thread(thread, |talk| talk.search_on(lookup));
            }
            Note::Repository { folder, repository } => {
                self.repository_read(folder, repository);
            }
            Note::WatchTerminal {
                window,
                watch,
                send,
            } => self.watch_terminal(window, watch, send),
            Note::Remote(heard) => self.remote_heard(heard),
            Note::Terminal { thread, run, told } => self.terminal_told((thread, run), told),
            _ => {}
        }
    }

    pub(super) fn on_time(&mut self, purpose: Purpose) {
        match purpose {
            Purpose::Show | Purpose::Bodies | Purpose::NoteDoing | Purpose::Guests => {}
            Purpose::SaveTalk(thread) => self.with_thread(thread, Talk::save),
            Purpose::SaveUnsent(thread) => self.save_unsent(thread),
            Purpose::GiveUpPage(thread, key) => self.took_too_long((thread, key)),
            Purpose::Idle(thread) => self.close_idle(thread),
            Purpose::Kept(thread) => self.let_go(thread),
            Purpose::Sorting(thread) => self.give_up_sorting(thread),
            Purpose::Compact(thread) => self.compact_resting(thread),
            Purpose::Appearance => self.follow_appearance(),
            Purpose::Flushed(window) => self.flush_unanswered(window),
            Purpose::QuitUnlisted => self.quit_when_typed(),
            Purpose::QuitQuestion => self.look_at_quit_question(),
            Purpose::Finish => self.stop_waiting(),
            Purpose::Details => self.show_details(),
            Purpose::Limits => self.mind_limits(),
            Purpose::Facts => self.tell_facts(),
            Purpose::PairingCode => self.forget_old_code(),
            Purpose::SaveSharing => self.save_sharing_again(),
        }
    }
}
