use gpui::{Context, FocusHandle, ScrollHandle, SharedString, Window};

use crate::end_many::{Resolved, end_order, hidden_line};
use crate::end_task::{self, Outcome};
use crate::format;
use crate::keys::{EndTask, EndTree};
use crate::model::{RowKey, Section};
use crate::sample::Identity;
use crate::shell::{Shell, Tone};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EndKind {
    Task,
    Tree,
    Group,
}

impl EndKind {
    pub fn action(self) -> &'static str {
        match self {
            EndKind::Task => "End task",
            EndKind::Tree => "End process tree",
            EndKind::Group => "End group",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EndStop {
    Ack,
    Cancel,
    Action,
}

pub struct Target {
    pub id: Identity,
    pub name: SharedString,
    pub critical: bool,
    pub depth: usize,
}

pub struct EndConfirm {
    pub kind: EndKind,
    pub title: String,
    pub targets: Vec<Target>,
    pub hidden: Option<String>,
    pub cursor_kept: bool,
    pub focus: FocusHandle,
    pub stop: EndStop,
    pub acknowledged: bool,
    pub opened: Option<f64>,
    pub scroll: ScrollHandle,
}

impl EndConfirm {
    pub fn needs_ack(&self) -> bool {
        self.targets.iter().any(|t| t.critical)
    }

    pub fn can_confirm(&self) -> bool {
        !self.needs_ack() || self.acknowledged
    }

    pub fn includes_self(&self) -> bool {
        let me = std::process::id();
        self.targets.iter().any(|t| t.id.pid == me)
    }

    fn stops(&self) -> &'static [EndStop] {
        if self.needs_ack() {
            &[EndStop::Ack, EndStop::Cancel, EndStop::Action]
        } else {
            &[EndStop::Cancel, EndStop::Action]
        }
    }

    pub fn step(&mut self, delta: isize) {
        let stops = self.stops();
        let n = stops.len() as isize;
        let i = stops.iter().position(|s| *s == self.stop).unwrap_or(0) as isize;
        self.stop = stops[(i + delta).rem_euclid(n) as usize];
    }
}

impl Shell {
    pub fn target(&self, node: usize, depth: usize) -> Target {
        let p = &self.model.tree.nodes[node];
        Target {
            id: p.id,
            name: p.name.clone(),
            critical: end_task::critical(&p.name, &p.exe),
            depth,
        }
    }

    pub fn resolve(&self, key: RowKey, kind: EndKind) -> Resolved {
        let tree = &self.model.tree;
        match (key, kind) {
            (RowKey::Process(_, id), EndKind::Task | EndKind::Tree) => {
                let node = tree.nodes.iter().position(|p| p.id == id)?;
                let name = &tree.nodes[node].name;
                let nodes: Vec<(usize, usize)> = match kind {
                    EndKind::Tree => {
                        let rows = tree.flatten(&Default::default());
                        let at = rows.iter().position(|r| r.node == node)?;
                        let depth = rows[at].depth;
                        let below = rows[at + 1..].iter().take_while(|r| r.depth > depth);
                        std::iter::once((node, depth))
                            .chain(below.map(|r| (r.node, r.depth)))
                            .collect()
                    }
                    _ => vec![(node, 0)],
                };
                let (kind, title) = match nodes.len() - 1 {
                    0 => (EndKind::Task, format!("End {name}?")),
                    1 => (EndKind::Tree, format!("End {name} and its child process?")),
                    n => (
                        EndKind::Tree,
                        format!("End {name} and its {n} child processes?"),
                    ),
                };
                Some((
                    kind,
                    title,
                    nodes.into_iter().map(|(n, d)| self.target(n, d)).collect(),
                ))
            }
            (RowKey::Header(Section::Group(gid)), EndKind::Group) => {
                let i = self.model.groups.iter().position(|g| g.id == gid)?;
                let nodes = self.model.members[i].flatten(tree, &Default::default());
                if nodes.is_empty() {
                    return None;
                }
                let name = &self.model.groups[i].def.name;
                let title = format!("End {} in {name}?", format::count(nodes.len()));
                let targets = nodes.iter().map(|r| self.target(r.node, r.depth)).collect();
                Some((EndKind::Group, title, targets))
            }
            _ => None,
        }
    }

    pub fn ask_end(
        &mut self,
        key: RowKey,
        kind: EndKind,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let resolved = match self.multi_selected(key) {
            Some(ids) => self.resolve_many(&ids, kind),
            None => self.resolve(key, kind),
        };
        self.open_end(resolved, window, cx);
    }

    pub fn open_end(&mut self, resolved: Resolved, window: &mut Window, cx: &mut Context<Self>) {
        let Some((kind, title, targets)) = resolved else {
            return;
        };
        self.menu = None;
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        let hidden = hidden_line(self.model.hidden(targets.iter().map(|t| t.id)));
        let cursor_kept = self.cursor_kept(&targets);
        self.ending = Some(EndConfirm {
            kind,
            title,
            targets,
            hidden,
            cursor_kept,
            focus,
            stop: EndStop::Cancel,
            acknowledged: false,
            opened: None,
            scroll: ScrollHandle::new(),
        });
        cx.notify();
    }

    pub fn close_end(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.ending.take().is_some() {
            window.focus(&self.focus, cx);
            cx.notify();
        }
    }

    pub fn confirm_end(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.ending.as_ref().is_some_and(EndConfirm::can_confirm) {
            return;
        }
        let Some(c) = self.ending.take() else {
            return;
        };
        window.focus(&self.focus, cx);
        let me = std::process::id();
        let (mut order, last): (Vec<_>, Vec<_>) = end_order(c.targets)
            .into_iter()
            .partition(|(id, _)| id.pid != me);
        order.extend(last);
        let effects = self.effects.clone();
        let work = cx
            .background_executor()
            .spawn(async move { effects.end_all(order) });
        cx.spawn(async move |this, cx| {
            let results = work.await;
            let _ = this.update(cx, |shell, cx| shell.report_end(&results, cx));
        })
        .detach();
        cx.notify();
    }

    fn report_end(&mut self, results: &[(SharedString, Outcome)], cx: &mut Context<Self>) {
        let (text, danger) = end_task::summary(results, self.elevated);
        let tone = if danger { Tone::Danger } else { Tone::Text };
        self.event = Some((text.into(), tone));
        cx.notify();
    }

    pub fn activate_end_stop(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(c) = self.ending.as_mut() else {
            return;
        };
        match c.stop {
            EndStop::Ack => c.acknowledged = !c.acknowledged,
            EndStop::Cancel => return self.close_end(window, cx),
            EndStop::Action => return self.confirm_end(window, cx),
        }
        cx.notify();
    }

    pub fn selected_key_live(&self, window: &Window) -> Option<RowKey> {
        let i = self.model.selected_index()?;
        self.keys_live(window)
            .then(|| self.model.key_at(i))
            .flatten()
    }

    pub fn on_end_task(&mut self, _: &EndTask, window: &mut Window, cx: &mut Context<Self>) {
        let Some(key) = self.end_key_live(window) else {
            return;
        };
        let kind = match key {
            RowKey::Process(..) => EndKind::Task,
            RowKey::Header(Section::Group(_)) => EndKind::Group,
            RowKey::Header(Section::All) => return,
        };
        self.ask_end(key, kind, window, cx);
    }

    pub fn on_end_tree(&mut self, _: &EndTree, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(key @ RowKey::Process(..)) = self.end_key_live(window) {
            self.ask_end(key, EndKind::Tree, window, cx);
        }
    }
}
