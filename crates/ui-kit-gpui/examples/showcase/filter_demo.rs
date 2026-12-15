use std::time::Instant;

use gpui::{
    AnyElement, AppContext, ClickEvent, Context, Entity, SharedString, Subscription, Window, div,
    prelude::*, px,
};
use ui_kit_gpui::chip::filter_chip;
use ui_kit_gpui::filter_list::{FilterItem, FilterList, FilterListEvent, FooterAction};
use ui_kit_gpui::glyph;
use ui_kit_gpui::selection::Glide;
use ui_kit_gpui::status_cell::{FileStatus, StatusCell};
use ui_kit_gpui::table::{Disclosure, NAME_MIN_WIDTH, RowMark, TreeRow, tree_row_glided};
use ui_kit_gpui::theme::palette;

use crate::Showcase;
use crate::page::{block, caption, page};

const BRANCHES: [(&str, &str); 7] = [
    ("main", "current"),
    ("develop", ""),
    ("feature/filter-list", ""),
    ("feature/status-cell", ""),
    ("release/2.1", ""),
    ("origin/main", "remote"),
    ("origin/hotfix/login", "remote"),
];
const REPOS: [(&str, &str, bool); 4] = [
    ("Core", "D:\\m\\TheApp\\Core", true),
    ("Git", "D:\\m\\TheApp\\Git", true),
    ("Start", "D:\\m\\TheApp\\Start", true),
    ("Old", "D:\\archive\\Old", false),
];
const FILES: [(FileStatus, &str, &str); 7] = [
    (FileStatus::Added, "filter_list.rs", "ui-kit-gpui/src"),
    (FileStatus::Modified, "table.rs", "ui-kit-gpui/src"),
    (FileStatus::Deleted, "picker_old.rs", "src/ui"),
    (FileStatus::Renamed, "status_cell.rs", "ui-kit-gpui/src"),
    (FileStatus::TypeChanged, "run.sh", "tools"),
    (FileStatus::Untracked, "notes.txt", ""),
    (FileStatus::Conflict, "Cargo.lock", ""),
];
const TREE: [&str; 5] = [
    "chrome.exe",
    "Code.exe",
    "explorer.exe",
    "git.exe",
    "showcase.exe",
];

pub struct Demo {
    pub branches: Entity<FilterList>,
    repos: Entity<FilterList>,
    said: SharedString,
    tree: Glide,
    tree_at: usize,
    _events: [Subscription; 2],
}

impl Demo {
    pub fn new(window: &mut Window, cx: &mut Context<Showcase>) -> Self {
        let p = palette();
        let items = BRANCHES
            .iter()
            .map(|&(name, kind)| {
                let item = FilterItem::new(name).disabled(kind == "current");
                let item = if kind == "current" {
                    item.color(p.accent)
                } else {
                    item
                };
                if kind.is_empty() {
                    item
                } else {
                    item.trailing(kind)
                }
            })
            .collect();
        let branches = cx.new(|cx| FilterList::new("Find a branch", cx).with_items(items, cx));
        let repo_items = REPOS
            .iter()
            .map(|&(name, path, exists)| {
                let item = FilterItem::new(name)
                    .detail(path)
                    .search(path)
                    .faded(!exists);
                if exists {
                    item
                } else {
                    item.trailing("missing").disabled(true)
                }
            })
            .collect();
        let footer = vec![
            FooterAction::new(glyph::FOLDER_OPEN, "Open folder..."),
            FooterAction::new(glyph::X, "Close repository").at_end(),
        ];
        let repos = cx.new(|cx| {
            FilterList::new("Find a repository", cx)
                .with_width(440.0)
                .with_footer(footer)
                .with_items(repo_items, cx)
        });
        let say = |label: &'static str, names: Vec<&'static str>| {
            move |this: &mut Showcase,
                  _: Entity<FilterList>,
                  e: &FilterListEvent,
                  cx: &mut Context<Showcase>| {
                this.filter.said = match *e {
                    FilterListEvent::Chosen(i) => format!("{label}: chose {}", names[i]),
                    FilterListEvent::Action(i) => format!("{label}: footer action {i}"),
                    FilterListEvent::Dismissed => format!("{label}: dismissed"),
                }
                .into();
                cx.notify();
            }
        };
        let events = [
            cx.subscribe(
                &branches,
                say("Branches", BRANCHES.iter().map(|b| b.0).collect()),
            ),
            cx.subscribe(
                &repos,
                say("Repositories", REPOS.iter().map(|r| r.0).collect()),
            ),
        ];
        let _ = window;
        Demo {
            branches,
            repos,
            said: "Up, Down, Home and End move; Enter chooses; Escape dismisses.".into(),
            tree: Glide::default(),
            tree_at: 1,
            _events: events,
        }
    }
}

pub fn page_view(
    view: &mut Showcase,
    window: &mut Window,
    cx: &mut Context<Showcase>,
) -> AnyElement {
    let d = &mut view.filter;
    let lists = div()
        .flex()
        .items_start()
        .gap(px(20.0))
        .child(d.branches.clone())
        .child(d.repos.clone());
    let filter = div()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(lists)
        .child(caption(d.said.clone()));
    let files = div()
        .w(px(420.0))
        .flex()
        .flex_col()
        .children(FILES.iter().map(|&(s, name, dir)| {
            div()
                .h(px(26.0))
                .px(px(14.0))
                .flex()
                .items_center()
                .child(StatusCell::new(s, name).dir(dir))
        }));
    let now = Instant::now();
    d.tree.follow(Some(d.tree_at), now);
    if d.tree.moving(now) {
        window.request_animation_frame();
    }
    let p = palette();
    let rows = div()
        .w(px(420.0))
        .flex()
        .flex_col()
        .children(TREE.iter().enumerate().map(|(i, &name)| {
            let row = TreeRow {
                name: name.into(),
                depth: 0,
                disclosure: Disclosure::Leaf,
                cells: Vec::new(),
                selected: false,
                tooltip: name.into(),
                name_min_width: NAME_MIN_WIDTH,
            };
            let mark = if i == d.tree_at {
                RowMark::Focused
            } else {
                RowMark::Plain
            };
            tree_row_glided(
                ("glide", i),
                row,
                mark,
                p.text,
                d.tree.highlight(i, now),
                |_, _| {},
            )
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.filter.tree_at = i;
                cx.notify();
            }))
        }));
    let chip = |id: &'static str, label: &'static str| {
        div().flex().w(px(240.0)).child(
            filter_chip(id, label, format!("Remove the filter {label}")).on_click(cx.listener(
                move |this, _: &ClickEvent, _, cx| {
                    this.filter.said = format!("Chip: removed {label}").into();
                    cx.notify();
                },
            )),
        )
    };
    let chips = div()
        .flex()
        .gap(px(20.0))
        .child(chip("chip-short", "README.md"))
        .child(chip(
            "chip-long",
            "crates/engine/src/render/pipeline/shadow_pass.rs",
        ));
    page(
        "Filter list and status cell",
        "A popup list with a filter field, a selected row the keys move, and the file status letter.",
    )
    .child(block("Filter list", Some("filter_list::FilterList; type to filter"), filter))
    .child(block("Filter chip", Some("chip::filter_chip; a long label is cut at its start"), chips))
    .child(block("Status cell", Some("status_cell::StatusCell; A M D R T U !"), files))
    .child(block("Row highlight glide", Some("selection::Glide with table::tree_row_glided; click a row"), rows))
    .into_any_element()
}
