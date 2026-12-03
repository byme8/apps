use gpui::{Context, DismissEvent, Pixels, Point, Window, prelude::*};
use ui_kit_gpui::menu::{ContextMenu, MenuItem};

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
        let mut items = vec![
            item(
                "Show in log".into(),
                row.leaf.is_some() || row.key == super::branches::ALL_KEY,
                Box::new(move |s, _, cx| s.activate_branch(&show_key, cx)),
            )
            .shortcut("Enter"),
        ];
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
        cx.notify();
    }

    pub fn show_view(&mut self, view: View, cx: &mut Context<Self>) {
        if view == View::Compare && self.compare_refs.is_none() {
            return;
        }
        self.view = view;
        cx.notify();
    }
}
