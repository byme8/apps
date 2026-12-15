use gpui::{Context, Window};

use super::dialogs::Dialog;
use super::ops_ui::OpAction;
use super::shell::Shell;
use crate::worktree;

impl Shell {
    pub fn ask_delete_path(
        &mut self,
        rel: String,
        permanent: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let folder = self
            .files
            .row_of(&rel)
            .is_some_and(|i| self.files.rows[i].entry.is_dir);
        let what = if folder {
            format!("{rel} and everything in it")
        } else {
            rel.clone()
        };
        let trash = worktree::TRASH;
        let (title, body, confirm) = if permanent {
            (
                format!("Delete {rel} permanently?"),
                format!("{what} will be deleted from disk. This cannot be undone."),
                "Delete permanently".to_string(),
            )
        } else {
            (
                format!("Move {rel} to the {trash}?"),
                format!("{what} will be moved to the {trash}, where you can restore it."),
                format!("Move to {trash}"),
            )
        };
        let dialog = Dialog::Confirm {
            title,
            body,
            confirm,
            danger: permanent,
            action: OpAction::RemovePath { rel, permanent },
        };
        self.ask(dialog, window, cx);
    }

    pub fn delete_selected_file(
        &mut self,
        permanent: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(rel) = self.files.sel.clone().filter(|_| self.chords_live()) {
            self.ask_delete_path(rel, permanent, window, cx);
        }
    }
}
