use gpui::{ClipboardItem, Context, DismissEvent, Pixels, Point, Window, prelude::*};
use ui_kit_gpui::menu::{ContextMenu, MenuItem};

use super::dialogs::Dialog;
use super::format;
use super::ops_ui::OpAction;
use super::shell::Shell;

type Run = Box<dyn Fn(&mut Shell, &mut Window, &mut Context<Shell>)>;

impl Shell {
    pub fn open_log_menu(
        &mut self,
        index: usize,
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(commit) = self.log.commits.get(index) else {
            return;
        };
        let hash = commit.hash.clone();
        let subject = commit.subject.clone();
        let short = format::short(&hash).to_string();
        let onto = self.head_label_short();
        let is_head = self.head.hash.as_deref() == Some(hash.as_str());
        let idle = !self.busy();
        let this = cx.entity().downgrade();
        let item = |label: String, enabled: bool, run: Run| {
            let this = this.clone();
            MenuItem::action(label, enabled, move |window, cx| {
                let _ = this.update(cx, |shell, cx| run(shell, window, cx));
            })
        };
        let pick = (hash.clone(), short.clone(), onto.clone(), subject);
        let detach = (hash.clone(), short.clone());
        let items = vec![
            item(
                format!("Cherry-pick onto {onto}"),
                idle && !is_head && self.head.hash.is_some(),
                Box::new(move |s, w, cx| {
                    let (hash, short, onto, subject) = pick.clone();
                    let dialog = Dialog::Confirm {
                        title: format!("Cherry-pick {short} onto {onto}?"),
                        body: format!(
                            "Applies the change from \u{201C}{subject}\u{201D} as a new commit on {onto}."
                        ),
                        confirm: "Cherry-pick".into(),
                        danger: false,
                        action: OpAction::CherryPick { hash, onto },
                    };
                    s.ask(dialog, w, cx);
                }),
            ),
            item(
                "Checkout this commit (detached)".into(),
                idle && !(is_head && self.head.branch.is_none()),
                Box::new(move |s, w, cx| {
                    let (hash, short) = detach.clone();
                    let dialog = Dialog::Confirm {
                        title: format!("Check out {short}?"),
                        body: "You will be on this commit, not on a branch (detached HEAD). New commits made there belong to no branch until you create one.".into(),
                        confirm: "Check out".into(),
                        danger: false,
                        action: OpAction::CheckoutDetached(hash),
                    };
                    s.ask(dialog, w, cx);
                }),
            ),
            MenuItem::separator(),
            item(
                "Copy hash".into(),
                true,
                Box::new(move |_, _, cx| {
                    cx.write_to_clipboard(ClipboardItem::new_string(hash.clone()))
                }),
            ),
        ];
        let menu = cx.new(|cx| ContextMenu::new(at, items, window, cx));
        let subscription = cx.subscribe(&menu, |shell, _, _: &DismissEvent, cx| {
            shell.menu = None;
            cx.notify();
        });
        self.menu = Some((menu, subscription));
        cx.notify();
    }

    pub fn head_label_short(&self) -> String {
        match (&self.head.branch, &self.head.hash) {
            (Some(b), _) => b.clone(),
            (None, Some(h)) => format!("HEAD ({})", format::short(h)),
            (None, None) => "HEAD".into(),
        }
    }
}
