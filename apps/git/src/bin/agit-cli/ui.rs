#[path = "../../ui/key_check.rs"]
pub mod key_check;
#[path = "../../ui/key_conflicts.rs"]
pub mod key_conflicts;
#[path = "../../ui/key_table.rs"]
pub mod key_table;
#[path = "../../ui/keys.rs"]
pub mod keys;
#[path = "../../ui/lsp_keys.rs"]
pub mod lsp_keys;

pub mod settings {
    pub fn open(_: &mut gpui::App) {}
}
