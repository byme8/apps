use gpui::{Context, Window};

use super::history_rows::RowKey;
use super::shell::Shell;
use crate::git::history::Step;
use crate::git::history_restore::Target;

impl Shell {
    pub fn launch_history(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.launch.history.clone() else {
            return;
        };
        let newest = self.open_history().and_then(|h| {
            let holds = |s: &&Step| s.changes.iter().any(|c| c.path == path);
            h.steps.iter().rev().find(holds).map(|s| s.id)
        });
        if let Some(id) = newest {
            self.launch.history = None;
            self.set_step_open(id, true, cx);
            self.select_history(RowKey::File(id, path), cx);
        }
    }

    pub fn launch_history_popup(
        &mut self,
        popup: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(RowKey::File(step, path)) = self.history.sel.clone() else {
            return false;
        };
        window.focus(&self.history.focus, cx);
        match popup {
            "restore" => {
                let before = true;
                self.ask_restore(Target::File { step, path, before }, window, cx)
            }
            "restore-all" => {
                let steps = self.open_history().map(|h| &h.steps);
                let first = steps.and_then(|s| s.first()).map(|s| s.id);
                self.ask_restore(Target::Start(first), window, cx)
            }
            "file-history" => self.show_file_history(path, window, cx),
            "reset-history" => self.ask_reset_history(window, cx),
            _ => cx.on_next_frame(window, |s, window, cx| s.file_menu_at_selection(window, cx)),
        }
        true
    }
}
