use crate::desk::{Desk, WindowName};
use crate::harness::Harness;
use crate::link::around::board::{Apparatus, Blocked, BoardAct, BoardCard};
use crate::link::outlet::board::Board;
use crate::server::ServerState;
use crate::thread::ThreadId;

const TITLE: &str = "Main agent";
const FOLDER: &str = "apparatus";

fn can_lead(harness: &&Harness) -> bool {
    harness.is_ready() && harness.harness_tools
}

impl Desk {
    pub(in crate::desk) fn act_on_board(&mut self, name: WindowName, act: BoardAct) {
        let is_on = self.store.saved().apparatus.is_on;
        match act {
            BoardAct::Switch { is_on: wanted } if wanted == is_on => {}
            BoardAct::Switch { .. } if !self.store.is_listed() || self.is_asking(name) => {}
            BoardAct::Switch { is_on: true } => {
                if self.allow_main() {
                    self.close_window_thread(name);
                }
            }
            BoardAct::Switch { is_on: false } => self.switch_off(name),
            BoardAct::ShowBoard if is_on => self.close_window_thread(name),
            BoardAct::ShowMain if is_on => {
                if let Some(main) = self.store.saved().apparatus.main {
                    self.open(name, main);
                }
            }
            BoardAct::ShowBoard | BoardAct::ShowMain => {}
            BoardAct::Move { thread, to } => self.move_card(name, ThreadId(thread), to),
            BoardAct::Look { thread } => self.look_before(ThreadId(thread)),
            BoardAct::Go { thread, is_sure } => self.go(ThreadId(thread), is_sure),
            BoardAct::Start { thread } => self.start_waiting(ThreadId(thread)),
            BoardAct::Fork { thread } => self.show_fork(name, ThreadId(thread)),
            BoardAct::NewTask { is_shown } => self.show_new_task(name, is_shown),
            BoardAct::GroupBy { by } if is_on => self.group_boards(by),
            BoardAct::Fold { board, is_folded } if is_on => self.fold_board(&board, is_folded),
            BoardAct::MoveBoard { board, step } if is_on => self.move_board(&board, &step),
            BoardAct::GroupBy { .. } | BoardAct::Fold { .. } | BoardAct::MoveBoard { .. } => {}
            BoardAct::KeepBack => self.keep_back(),
        }
    }

    pub(in crate::desk) fn allow_main(&mut self) -> bool {
        if self.store.saved().apparatus.is_on {
            return true;
        }
        if self.blocked().is_some() {
            return false;
        }
        self.store.change(|saved| saved.apparatus.is_on = true);
        self.sorting.try_again();
        self.renew_main();
        true
    }

    fn switch_off(&mut self, name: WindowName) {
        self.store.change(|saved| saved.apparatus.is_on = false);
        self.leave_new_task(name);
        let main = self.store.saved().apparatus.main;
        if self.open_in(name).is_some_and(|open| Some(open) != main) {
            return;
        }
        match self.last_visited(name).or_else(|| self.latest_used()) {
            Some(thread) => self.open(name, thread),
            None => self.close_window_thread(name),
        }
    }

    fn latest_used(&self) -> Option<ThreadId> {
        let threads = self.store.saved().threads.iter();
        let listed = threads.filter(|record| record.is_listed());
        let latest = listed.max_by_key(|record| (record.used, record.id.0))?;
        Some(latest.id)
    }

    pub(in crate::desk) fn renew_main(&mut self) {
        let apparatus = self.store.saved().apparatus;
        if !self.store.is_listed() || !apparatus.is_on {
            return;
        }
        let folder = self.store.folder().join(FOLDER);
        if let Err(error) = std::fs::create_dir_all(&folder) {
            eprintln!("harness: cannot make {}: {error}", folder.display());
        }
        let is_there = apparatus
            .main
            .is_some_and(|id| self.store.thread(id).is_some());
        let leader = self.leader().map(|harness| harness.id.clone());
        if let Some(leader) = leader.filter(|_| !is_there) {
            self.store.make_main(&leader, &folder, TITLE);
        }
    }

    fn leader(&self) -> Option<&Harness> {
        let last = self.store.saved().last_harness.as_ref();
        let mut able = self.harnesses.iter().filter(can_lead);
        let last = able.clone().find(|harness| Some(&harness.id) == last);
        last.or_else(|| able.next())
    }

    fn blocked(&self) -> Option<Blocked> {
        let apparatus = self.store.saved().apparatus;
        let is_known = !self.harnesses.is_empty();
        if apparatus.is_on || self.leader().is_some() || !is_known && apparatus.main.is_some() {
            return None;
        }
        if !is_known && self.server == ServerState::Starting {
            return Some(Blocked::Starting);
        }
        Some(Blocked::NoAgent)
    }

    fn card_here(&self, open: ThreadId) -> Option<BoardCard> {
        if self.store.saved().apparatus.is_on {
            self.card_shown(open)
        } else {
            self.task_shown(open)
        }
    }

    pub(in crate::desk) fn board_of_apparatus(&self, open: Option<ThreadId>) -> Board {
        let apparatus = self.store.saved().apparatus;
        Board {
            apparatus: Apparatus {
                is_on: apparatus.is_on,
                main: apparatus.main.map(|main| main.0),
                blocked: self.blocked(),
            },
            cards: self.listing.board.clone(),
            lanes: self.listing.lanes.clone(),
            here: open.and_then(|open| self.card_here(open)),
            going: self.going.shown.clone(),
            leading: self.leading(),
        }
    }
}
