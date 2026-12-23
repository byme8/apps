use gpui::{Rgba, SharedString};
use ui_kit_gpui::theme::palette;

use crate::format;
use crate::model::Section;
use crate::shell::Shell;

impl Shell {
    pub fn section_label(&self, section: Section) -> (SharedString, SharedString, Option<Rgba>) {
        let m = &self.model;
        let count = |shown: usize, total: usize| -> SharedString {
            if m.filter_active() {
                format!("{shown} of {}", format::count(total)).into()
            } else {
                format::count(total).into()
            }
        };
        match section {
            Section::All => (
                "All processes".into(),
                count(m.filter_count(), m.tree.nodes.len()),
                None,
            ),
            Section::Group(id) => {
                let i = m.groups.iter().position(|g| g.id == id).unwrap_or(0);
                let g = &m.groups[i];
                match g.problem() {
                    None => {
                        let n = m.members.get(i).map_or(0, |x| x.count);
                        (g.def.name.clone().into(), count(m.group_shown(i), n), None)
                    }
                    Some(problem) => {
                        let danger = Some(palette().danger_text);
                        (g.def.name.clone().into(), problem.into(), danger)
                    }
                }
            }
        }
    }
}
