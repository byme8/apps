use std::sync::OnceLock;

use gpui::{Action, Context, KeybindingKeystroke, Window};
use nucleo_matcher::pattern::{CaseMatching, Normalization, Pattern};
use nucleo_matcher::{Config, Matcher, Utf32Str};

use super::keys::{
    AskAgent, CloseTab, CommitChanges, NavigateBack, NavigateForward, NextChange, OpenBranchPicker,
    OpenRepoSwitcher, PreviousChange, Refresh, SaveFile, ShowBranches, ShowChanges, ShowCompare,
    ShowFiles, ShowHistory, ShowLog, ShowRepos, ToggleTerminal,
};
use super::ops_ui::OpAction;
use super::shell::Shell;
use crate::git::ops::PullMode;

type Call = fn(&mut Shell, &mut Window, &mut Context<Shell>);

pub enum Run {
    Key(fn() -> Box<dyn Action>),
    Call(Call),
}

pub struct AppAction {
    pub title: &'static str,
    pub group: &'static str,
    pub run: Run,
}

fn key(title: &'static str, group: &'static str, action: fn() -> Box<dyn Action>) -> AppAction {
    AppAction {
        title,
        group,
        run: Run::Key(action),
    }
}

fn call(title: &'static str, group: &'static str, run: Call) -> AppAction {
    AppAction {
        title,
        group,
        run: Run::Call(run),
    }
}

fn pull(shell: &mut Shell, mode: PullMode, cx: &mut Context<Shell>) {
    if shell.pull_enabled() {
        shell.run_op(OpAction::Pull(mode), cx);
    }
}

fn push(shell: &mut Shell, _: &mut Window, cx: &mut Context<Shell>) {
    let (Some(branch), Some(_)) = (shell.head.branch.clone(), shell.head.hash.as_ref()) else {
        return;
    };
    let has_upstream = shell.head_ref().is_some_and(|r| r.upstream.is_some());
    shell.run_op(
        OpAction::Push {
            branch,
            has_upstream,
        },
        cx,
    );
}

pub fn catalog() -> &'static [AppAction] {
    static CATALOG: OnceLock<Vec<AppAction>> = OnceLock::new();
    CATALOG.get_or_init(|| {
        vec![
            call("New File...", "Files", |s, w, cx| {
                s.new_item_here(false, w, cx)
            }),
            call("New Folder...", "Files", |s, w, cx| {
                s.new_item_here(true, w, cx)
            }),
            key("Save File", "Editor", || Box::new(SaveFile)),
            key("Close Tab", "Editor", || Box::new(CloseTab)),
            key("Next Change", "Editor", || Box::new(NextChange)),
            key("Previous Change", "Editor", || Box::new(PreviousChange)),
            key("Commit", "Git", || Box::new(CommitChanges)),
            call("Fetch", "Git", |s, _, cx| s.run_op(OpAction::Fetch, cx)),
            call("Pull (fast-forward)", "Git", |s, _, cx| {
                pull(s, PullMode::FastForward, cx)
            }),
            call("Pull (rebase)", "Git", |s, _, cx| {
                pull(s, PullMode::Rebase, cx)
            }),
            call("Pull (merge)", "Git", |s, _, cx| {
                pull(s, PullMode::Merge, cx)
            }),
            call("Push", "Git", push),
            key("Switch Branch...", "Git", || Box::new(OpenBranchPicker)),
            key("Open Folder or Repository...", "Navigate", || {
                Box::new(OpenRepoSwitcher)
            }),
            key("Back", "Navigate", || Box::new(NavigateBack)),
            key("Forward", "Navigate", || Box::new(NavigateForward)),
            key("Show Repositories", "Navigate", || Box::new(ShowRepos)),
            key("Show Branches", "Navigate", || Box::new(ShowBranches)),
            key("Show Changes", "Navigate", || Box::new(ShowChanges)),
            key("Show Files", "Navigate", || Box::new(ShowFiles)),
            key("Show History", "Navigate", || Box::new(ShowHistory)),
            key("Show Log", "Navigate", || Box::new(ShowLog)),
            key("Show Compare", "Navigate", || Box::new(ShowCompare)),
            key("Refresh", "Tools", || Box::new(Refresh)),
            key("Toggle Terminal", "Tools", || Box::new(ToggleTerminal)),
            call("Toggle LSP", "Tools", |s, _, cx| s.toggle_lsp(cx)),
            key("Ask Agent", "Tools", || Box::new(AskAgent)),
        ]
    })
}

fn keystroke_label(k: &KeybindingKeystroke) -> String {
    let m = k.modifiers();
    let platform = if cfg!(target_os = "macos") {
        "Cmd"
    } else {
        "Win"
    };
    let parts = [
        (m.control, "Ctrl"),
        (m.platform, platform),
        (m.alt, "Alt"),
        (m.shift, "Shift"),
    ];
    let mut label: Vec<String> = parts
        .into_iter()
        .filter(|(on, _)| *on)
        .map(|(_, name)| name.to_string())
        .collect();
    let mut chars = k.key().chars();
    let first = chars.next().map(|c| c.to_uppercase().collect::<String>());
    label.push(format!("{}{}", first.unwrap_or_default(), chars.as_str()));
    label.join("+")
}

pub fn shortcut_labels(window: &Window) -> Vec<String> {
    catalog()
        .iter()
        .map(|a| match &a.run {
            Run::Key(action) => window
                .highest_precedence_binding_for_action(action().as_ref())
                .map(|b| {
                    b.keystrokes()
                        .iter()
                        .map(keystroke_label)
                        .collect::<Vec<_>>()
                        .join(" ")
                })
                .unwrap_or_default(),
            Run::Call(_) => String::new(),
        })
        .collect()
}

pub fn rank_actions(query: &str) -> Vec<usize> {
    let all = catalog();
    if query.trim().is_empty() {
        return (0..all.len()).collect();
    }
    let mut matcher = Matcher::new(Config::DEFAULT);
    let pattern = Pattern::parse(query, CaseMatching::Smart, Normalization::Smart);
    let mut buf = Vec::new();
    let mut hits: Vec<(u32, usize)> = all
        .iter()
        .enumerate()
        .filter_map(|(i, a)| {
            let title = pattern.score(Utf32Str::new(a.title, &mut buf), &mut matcher);
            let both = format!("{} {}", a.group, a.title);
            let grouped = pattern.score(Utf32Str::new(&both, &mut buf), &mut matcher);
            Some((title.max(grouped)?, i))
        })
        .collect();
    hits.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    hits.into_iter().map(|(_, i)| i).collect()
}

impl Shell {
    pub(super) fn run_app_action(
        &mut self,
        at: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(action) = catalog().get(at) else {
            return;
        };
        self.close_search(window, cx);
        match &action.run {
            Run::Key(make) => window.dispatch_action(make(), cx),
            Run::Call(run) => run(self, window, cx),
        }
    }
}
