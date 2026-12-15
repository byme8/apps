use gpui::{Context, DismissEvent, Pixels, Point, Window, prelude::*};
use ui_kit_gpui::menu::{ContextMenu, MenuItem};

use super::branches::Leaf;
use super::copy_menu::copy_ref_item;
use super::dialogs::Dialog;
use super::ops_ui::OpAction;
use super::shell::{Shell, View};

type Run = Box<dyn Fn(&mut Shell, &mut Window, &mut Context<Shell>)>;

impl Shell {
    pub fn current_branch(&self) -> String {
        self.head.branch.clone().unwrap_or_else(|| "HEAD".into())
    }

    fn current_rev(&self) -> String {
        self.head
            .branch
            .as_ref()
            .map_or_else(|| "HEAD".into(), |b| format!("refs/heads/{b}"))
    }

    pub fn open_branch_menu(
        &mut self,
        key: &str,
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(row) = self.branch_rows.iter().find(|r| r.key == key).cloned() else {
            return;
        };
        let this = cx.entity().downgrade();
        let item = |label: String, enabled: bool, run: Run| {
            let this = this.clone();
            MenuItem::action(label, enabled, move |window, cx| {
                let _ = this.update(cx, |shell, cx| run(shell, window, cx));
            })
        };
        let show_key = key.to_string();
        let mut items = vec![item(
            "Show in log".into(),
            row.leaf.is_some() || row.key == super::branches::ALL_KEY,
            Box::new(move |s, _, cx| s.activate_branch(&show_key, cx)),
        )];
        if let Some(leaf) = row.leaf.clone() {
            let current = self.current_branch();
            let base = self.current_rev();
            let enabled = self.head.hash.is_some() && !(leaf.is_head || leaf.rev == base);
            items.push(item(
                format!("Compare with {current}"),
                enabled,
                Box::new(move |s, w, cx| s.open_compare(base.clone(), leaf.rev.clone(), w, cx)),
            ));
        }
        let idle = !self.busy();
        if let Some(leaf) = row.leaf.clone() {
            let local = leaf.rev.starts_with("refs/heads/");
            let remote = leaf.rev.starts_with("refs/remotes/");
            if local || remote {
                items.push(MenuItem::separator());
                let name = leaf.name.clone();
                let checkout = if local {
                    OpAction::Checkout(name.clone())
                } else {
                    OpAction::CheckoutRemote(name.clone())
                };
                items.push(item(
                    "Checkout".into(),
                    idle && !leaf.is_head,
                    Box::new(move |s, _, cx| s.run_op(checkout.clone(), cx)),
                ));
                if local {
                    items.push(item(
                        "Delete branch".into(),
                        idle && !leaf.is_head,
                        Box::new(move |s, _, cx| {
                            s.run_op(
                                OpAction::DeleteLocal {
                                    name: name.clone(),
                                    force: false,
                                },
                                cx,
                            )
                        }),
                    ));
                } else if let Some((remote, branch)) = name.split_once('/') {
                    let (remote, branch) = (remote.to_string(), branch.to_string());
                    items.push(item(
                        "Delete from remote".into(),
                        idle,
                        Box::new(move |s, w, cx| {
                            let dialog = Dialog::Confirm {
                                title: format!("Delete {branch} from {remote}?"),
                                body: format!("This deletes the branch on {remote} for everyone who uses it. Local branches are kept."),
                                confirm: "Delete from remote".into(),
                                danger: true,
                                action: OpAction::DeleteRemote {
                                    remote: remote.clone(),
                                    branch: branch.clone(),
                                },
                            };
                            s.ask(dialog, w, cx)
                        }),
                    ));
                }
            }
            items.extend(self.flow_menu_items(&leaf, cx));
            items.push(MenuItem::separator());
            items.push(copy_ref_item(&leaf));
        }
        items.push(MenuItem::separator());
        items.push(item(
            "Clean up branches...".into(),
            idle,
            Box::new(|s, w, cx| s.open_cleanup(w, cx)),
        ));
        if let Some((a, b)) = self.selected_pair() {
            items.push(MenuItem::separator());
            items.push(item(
                format!("Compare {} and {}", a.name, b.name),
                true,
                Box::new(move |s, w, cx| s.open_compare(a.rev.clone(), b.rev.clone(), w, cx)),
            ));
        }
        let menu = cx.new(|cx| ContextMenu::new(at, items, window, cx));
        let subscription = cx.subscribe(&menu, |shell, _, _: &DismissEvent, cx| {
            shell.menu = None;
            cx.notify();
        });
        self.menu = Some((menu, subscription));
        cx.notify();
    }

    pub fn open_compare(
        &mut self,
        a: String,
        b: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.ensure_panes(window, cx);
        let Some(compare) = self.compare.clone() else {
            return;
        };
        compare.update(cx, |view, cx| view.set_refs(a.clone(), b.clone(), cx));
        self.compare_refs = Some((a, b));
        self.view = View::Compare;
        if self.changes.mode != super::changes::LeftMode::Branches || self.chrome.sidebar.folders {
            self.use_branches(window, cx);
        }
        cx.notify();
    }

    pub fn selected_pair(&self) -> Option<(Leaf, Leaf)> {
        if self.branch_sel.len() != 2 {
            return None;
        }
        let focus = self.branch_sel.focus().cloned();
        let leaves: Vec<&Leaf> = self
            .branch_rows
            .iter()
            .filter(|r| self.branch_sel.contains(&r.key))
            .filter_map(|r| r.leaf.as_ref())
            .collect();
        let [x, y] = leaves.as_slice() else {
            return None;
        };
        if focus.as_deref() == Some(x.rev.as_str()) {
            Some(((*y).clone(), (*x).clone()))
        } else {
            Some(((*x).clone(), (*y).clone()))
        }
    }

    pub fn show_view(&mut self, view: View, cx: &mut Context<Self>) {
        self.view = view;
        cx.notify();
    }
}
