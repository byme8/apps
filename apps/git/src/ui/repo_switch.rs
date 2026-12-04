use gpui::{AnyElement, Context, Entity, FocusHandle, Subscription, Window, div, prelude::*, px};
use ui_kit_gpui::chrome::TITLE_HEIGHT;
use ui_kit_gpui::filter_list::{FilterItem, FilterList, FilterListEvent, FooterAction};
use ui_kit_gpui::glyph;
use ui_kit_gpui::inspect::InspectExt;

use super::shell::Shell;
use crate::recent::{self, Recent};

const SWITCH_WIDTH: f32 = 440.0;
const SWITCH_LEFT: f32 = 8.0;
const OPEN_FOLDER: usize = 0;
const CLOSE_REPO: usize = 1;

pub struct RepoSwitch {
    pub list: Entity<FilterList>,
    pub repos: Vec<Recent>,
    pub opener: Option<FocusHandle>,
    _events: Subscription,
}

fn item(r: &Recent) -> FilterItem {
    let missing = !r.exists();
    let item = FilterItem::new(r.name())
        .detail(r.shown())
        .search(r.path.to_string_lossy().into_owned())
        .faded(missing);
    if missing {
        item.trailing("missing")
    } else {
        item
    }
}

impl Shell {
    pub fn open_repo_switch(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.switcher.is_some() {
            self.close_switcher(window, cx);
            return;
        }
        if self.busy() {
            return;
        }
        let opener = window.focused(cx);
        let current = self
            .workspace
            .as_ref()
            .map(|w| w.root.clone())
            .or_else(|| self.repo.clone());
        let repos: Vec<Recent> = self
            .recent
            .iter()
            .filter(|r| {
                !current
                    .as_ref()
                    .is_some_and(|cur| recent::same(cur, &r.path))
            })
            .cloned()
            .collect();
        let items = repos.iter().map(item).collect();
        let footer = vec![
            FooterAction::new(glyph::FOLDER_OPEN, "Open folder..."),
            FooterAction::new(glyph::X, "Close repository").at_end(),
        ];
        let list = cx.new(|cx| {
            FilterList::new("Find a repository", cx)
                .with_width(SWITCH_WIDTH)
                .with_empty("No other repository opened before.")
                .with_footer(footer)
                .with_items(items, cx)
        });
        let events = cx.subscribe_in(
            &list,
            window,
            |shell, _, e: &FilterListEvent, window, cx| match *e {
                FilterListEvent::Chosen(i) => {
                    let r = shell
                        .switcher
                        .as_ref()
                        .and_then(|s| s.repos.get(i))
                        .cloned();
                    if let Some(r) = r {
                        shell.switch_to(r, window, cx);
                    }
                }
                FilterListEvent::Action(OPEN_FOLDER) => {
                    shell.close_switcher(window, cx);
                    shell.choose_folder(cx);
                }
                FilterListEvent::Action(CLOSE_REPO) => {
                    shell.close_switcher(window, cx);
                    shell.close_repo(cx);
                }
                FilterListEvent::Action(_) => {}
                FilterListEvent::Dismissed => shell.close_switcher(window, cx),
            },
        );
        list.update(cx, |l, cx| l.focus(window, cx));
        self.switcher = Some(RepoSwitch {
            list,
            repos,
            opener,
            _events: events,
        });
        cx.notify();
    }

    fn close_switcher(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let opener = self.switcher.take().and_then(|s| s.opener);
        self.return_focus(opener, window, cx);
        cx.notify();
    }

    pub fn switch_to(&mut self, r: Recent, window: &mut Window, cx: &mut Context<Self>) {
        self.close_switcher(window, cx);
        if self.busy() {
            return;
        }
        if r.exists() {
            self.open_path(r.path, true, cx);
        } else {
            self.ops.note = Some((format!("{} no longer exists.", r.shown()), true));
        }
    }

    #[cfg(test)]
    pub fn switch_choices(&self, cx: &gpui::App) -> Vec<Recent> {
        let Some(s) = self.switcher.as_ref() else {
            return Vec::new();
        };
        s.list
            .read(cx)
            .shown()
            .iter()
            .map(|&i| s.repos[i].clone())
            .collect()
    }

    #[cfg(test)]
    pub fn switch_selected(&self, cx: &gpui::App) -> Option<Recent> {
        let s = self.switcher.as_ref()?;
        s.list.read(cx).selected().map(|i| s.repos[i].clone())
    }

    pub fn switcher_overlay(&mut self, _: &mut Context<Self>) -> Option<AnyElement> {
        let list = self.switcher.as_ref()?.list.clone();
        Some(
            div()
                .id("switch-catcher")
                .absolute()
                .inset_0()
                .occlude()
                .child(
                    div()
                        .absolute()
                        .top(px(TITLE_HEIGHT))
                        .left(px(SWITCH_LEFT))
                        .child(list),
                )
                .inspect_as("repository switcher")
                .layer()
                .into_any_element(),
        )
    }
}
