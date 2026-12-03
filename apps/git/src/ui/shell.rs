use std::collections::HashSet;
use std::path::PathBuf;

use gpui::{
    Axis, Context, Entity, FocusHandle, IntoElement, ListAlignment, ListState, ParentElement,
    Render, ScrollHandle, SharedString, Styled, Subscription, Window, div, prelude::*, px,
};
use ui_kit_gpui::chrome::{TitleBarState, title_bar, title_content, window_edges};
use ui_kit_gpui::focus::focus_home;
use ui_kit_gpui::frame;
use ui_kit_gpui::menu::ContextMenu;
use ui_kit_gpui::selection::Selection;
use ui_kit_gpui::split::SplitState;
use ui_kit_gpui::text_field::TextField;
use ui_kit_gpui::theme::{fonts, palette, text};

use super::branches::{ALL_KEY, BranchRow, BranchTree};
use super::compare::{CompareView, FileDiffPane};
use super::details::Details;
use super::keys::{KEY_CONTEXT, Refresh};
use super::launch::Launch;
use super::log_model::LogModel;
use crate::git::log::LogHandle;
use crate::git::refs::Refs;
use crate::git::repo::Head;

pub const LIST_OVERDRAW: f32 = 200.0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Pane {
    Branches,
    Log,
    Files,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum View {
    Log,
    Compare,
}

pub struct Splits {
    pub outer: SplitState,
    pub center: SplitState,
    pub bottom: SplitState,
}

pub struct Shell {
    title: TitleBarState,
    _frame: Subscription,
    pub focus: FocusHandle,
    pub repo: Option<PathBuf>,
    pub repo_error: Option<SharedString>,
    pub head: Head,
    pub tree: BranchTree,
    pub branch_rows: Vec<BranchRow>,
    pub branch_sel: Selection<String>,
    pub collapsed: HashSet<String>,
    pub branch_list: ListState,
    pub scope_key: String,
    pub log: LogModel,
    pub log_list: ListState,
    pub log_handle: Option<LogHandle>,
    pub log_gen: u64,
    pub details: Details,
    pub file_sel: Option<usize>,
    pub files_list: ListState,
    pub message_scroll: ScrollHandle,
    pub diff: Option<Entity<FileDiffPane>>,
    pub compare: Option<Entity<CompareView>>,
    pub compare_refs: Option<(String, String)>,
    pub view: View,
    pub pane: Pane,
    pub log_filter: Entity<TextField>,
    pub branch_filter: Entity<TextField>,
    _filters: [Subscription; 2],
    pub splits: Splits,
    pub menu: Option<(Entity<ContextMenu>, Subscription)>,
    pub opening: bool,
    pub meta_loading: bool,
    pub meta_gen: u64,
    pub launch: Launch,
}

fn list_state() -> ListState {
    ListState::new(0, ListAlignment::Top, px(LIST_OVERDRAW))
}

impl Shell {
    pub fn new(arg: Option<PathBuf>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        let log_filter = cx.new(|cx| {
            TextField::new(cx)
                .with_placeholder("Filter by message, author or hash")
                .with_label("Filter commits")
        });
        let branch_filter = cx.new(|cx| {
            TextField::new(cx)
                .with_placeholder("Filter branches")
                .with_label("Filter branches")
        });
        let filters = [
            cx.subscribe_in(&log_filter, window, Self::on_log_filter_event),
            cx.subscribe_in(&branch_filter, window, Self::on_branch_filter_event),
        ];
        let mut shell = Shell {
            title: TitleBarState::default(),
            _frame: frame::follow(window, cx),
            focus,
            repo: None,
            repo_error: None,
            head: Head::default(),
            tree: BranchTree::new(&Refs::default()),
            branch_rows: Vec::new(),
            branch_sel: Selection::default(),
            collapsed: HashSet::new(),
            branch_list: list_state(),
            scope_key: ALL_KEY.into(),
            log: LogModel::new(None, ""),
            log_list: list_state(),
            log_handle: None,
            log_gen: 0,
            details: Details::None,
            file_sel: None,
            files_list: list_state(),
            message_scroll: ScrollHandle::new(),
            diff: None,
            compare: None,
            compare_refs: None,
            view: View::Log,
            pane: Pane::Log,
            log_filter,
            branch_filter,
            _filters: filters,
            splits: Splits {
                outer: SplitState::fixed(Axis::Horizontal, 340.0, 200.0, 420.0),
                center: SplitState::ratio(Axis::Vertical, 0.58, 140.0, 160.0),
                bottom: SplitState::ratio(Axis::Horizontal, 0.38, 260.0, 260.0),
            },
            menu: None,
            opening: false,
            meta_loading: false,
            meta_gen: 0,
            launch: Launch::default(),
        };
        let explicit = arg.is_some();
        if let Some(path) = arg.or_else(|| std::env::current_dir().ok()) {
            shell.open_path(path, explicit, cx);
        }
        shell
    }

    pub fn repo_name(&self) -> Option<String> {
        let repo = self.repo.as_ref()?;
        Some(repo.file_name().map_or_else(
            || repo.display().to_string(),
            |n| n.to_string_lossy().into_owned(),
        ))
    }

    pub fn keys_live(&self, window: &Window) -> bool {
        self.focus.is_focused(window) && self.menu.is_none()
    }

    pub fn ensure_panes(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(repo) = self.repo.clone() else {
            return;
        };
        if self.diff.is_none() {
            self.diff = Some(cx.new(|cx| FileDiffPane::new(repo.clone(), window, cx)));
            if self.file_sel.is_some() {
                self.show_selected_file(cx);
            }
        }
        if self.compare.is_none() {
            self.compare = Some(cx.new(|cx| CompareView::new(repo, window, cx)));
        }
    }
}

impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.ensure_panes(window, cx);
        self.apply_launch(window, cx);
        let colors = palette();
        let name = self.repo_name();
        let title = title_content()
            .child("NoBS Git")
            .children(name.map(|n| div().text_color(colors.text_dim).child(n)));
        let root = focus_home(div().id("shell"), &self.focus)
            .key_context(KEY_CONTEXT)
            .track_focus(&self.focus);
        self.nav_actions(root, cx)
            .on_action(cx.listener(|shell, _: &Refresh, _, cx| shell.refresh(cx)))
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(colors.canvas)
            .font_family(fonts(cx).body.clone())
            .text_size(px(text::BODY))
            .text_color(colors.text)
            .child(title_bar(title, &self.title, window))
            .child(div().flex_1().min_h_0().flex().child(self.body(cx)))
            .child(self.status_bar())
            .child(window_edges(window))
            .children(self.menu.as_ref().map(|(menu, _)| menu.clone()))
    }
}
