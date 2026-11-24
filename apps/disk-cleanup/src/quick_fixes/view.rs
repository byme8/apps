use gpui::{
    Context, Div, ElementId, FocusHandle, PromptButton, PromptLevel, ScrollHandle, SharedString,
    Stateful, Window, div, prelude::*, px,
};

use super::{Finding, inspect};
use crate::app::DiskView;
use crate::theme::{self, space, text};
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::scrollbar::{HIT_WIDTH, scrollbar};
use ui_kit_gpui::widgets::{button, labelled};

pub struct QuickFixes {
    expanded: Option<bool>,
    pub(crate) toggle: FocusHandle,
    scroll: ScrollHandle,
    busy: bool,
    findings: Vec<Finding>,
    status: String,
}

impl QuickFixes {
    pub(crate) fn new(cx: &mut Context<DiskView>) -> Self {
        Self {
            expanded: None,
            toggle: cx.focus_handle().tab_stop(true),
            scroll: ScrollHandle::new(),
            busy: false,
            findings: Vec::new(),
            status: "Check usage to find developer caches and other cleanup options.".into(),
        }
    }
}

impl DiskView {
    pub(crate) fn refresh_quick_fixes(&mut self, cx: &mut Context<Self>) {
        if self.quick_fixes.busy {
            return;
        }
        self.quick_fixes.busy = true;
        self.quick_fixes.status = "Checking developer disk usage…".into();
        let work = cx.background_executor().spawn(async move { inspect() });
        cx.spawn(async move |this, cx| {
            let findings = work.await;
            let _ = this.update(cx, |this, cx| {
                this.quick_fixes.findings = findings;
                this.quick_fixes.busy = false;
                this.quick_fixes.status = if this.quick_fixes.findings.is_empty() {
                    "No supported developer storage found.".into()
                } else {
                    "Cache sizes are estimates. Checks cover standard cache locations and the active pnpm store."
                        .into()
                };
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn confirm_quick_fix(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if self.quick_fixes.busy || self.state.keys_blocked() {
            return;
        }
        let Some(finding) = self.quick_fixes.findings.get(index) else {
            return;
        };
        let Some(target) = finding.target.clone() else {
            return;
        };
        let title = finding.title;
        let prompt = window.prompt(
            PromptLevel::Warning,
            &format!("Clean {title}?"),
            Some(&finding.detail),
            &[PromptButton::cancel("Cancel"), PromptButton::new("Clean")],
            cx,
        );
        self.quick_fixes.busy = true;
        let executor = cx.background_executor().clone();
        cx.spawn(async move |this, cx| {
            if !matches!(prompt.await, Ok(1)) {
                let _ = this.update(cx, |this, cx| {
                    this.quick_fixes.busy = false;
                    cx.notify();
                });
                return;
            }
            let _ = this.update(cx, |this, cx| {
                this.quick_fixes.status = format!("Cleaning {title}…");
                cx.notify();
            });
            let (result, findings) = executor
                .spawn(async move { (target.clean(), inspect()) })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.quick_fixes.findings = findings;
                this.quick_fixes.busy = false;
                this.quick_fixes.status = match result {
                    Ok(()) => format!("Cleaned {title}. Usage has been refreshed."),
                    Err(error) => format!("Could not finish cleaning {title}. {error}"),
                };
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
}

#[cfg(target_os = "macos")]
impl DiskView {
    fn open_xcode(&mut self, cx: &mut Context<Self>) {
        let work = cx
            .background_executor()
            .spawn(async { super::command::open_xcode() });
        cx.spawn(async move |this, cx| {
            let result = work.await;
            let _ = this.update(cx, |this, cx| {
                this.quick_fixes.status = match result {
                    Ok(_) => {
                        "Open Xcode Settings › Components to manage simulator runtimes.".into()
                    }
                    Err(error) => format!("Could not open Xcode. {error}"),
                };
                cx.notify();
            });
        })
        .detach();
    }
}

fn control(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    enabled: bool,
) -> Stateful<Div> {
    let label = label.into();
    labelled(button(id, label.clone(), enabled), label)
}

pub fn render(view: &DiskView, window: &Window, cx: &mut Context<DiskView>) -> impl IntoElement {
    let state = &view.quick_fixes;
    let p = theme::palette();
    let expanded = state
        .expanded
        .unwrap_or(view.state.current_screen() == crate::state::Screen::Welcome);
    let enabled = !state.busy && !view.state.keys_blocked();
    let mut refresh = control("check-quick-fixes", "Check usage", enabled);
    if enabled {
        refresh = refresh.on_click(cx.listener(|this, _, _, cx| this.refresh_quick_fixes(cx)));
    }
    let header = div()
        .flex()
        .items_center()
        .gap(px(space::ITEM_X))
        .child(
            div()
                .flex_1()
                .font_weight(theme::STRONG)
                .child("Quick Fixes"),
        )
        .child(
            control(
                "toggle-quick-fixes",
                if expanded { "Collapse" } else { "Expand" },
                true,
            )
            .track_focus(&state.toggle)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.quick_fixes.expanded = Some(!expanded);
                cx.notify();
            })),
        )
        .when(expanded, |header| header.child(refresh));

    let mut panel = div()
        .flex_none()
        .flex()
        .flex_col()
        .gap(px(space::ITEM_X))
        .px(px(crate::theme::layout::STATUS_PAD_X))
        .py(px(space::ITEM_X))
        .border_b_1()
        .border_color(p.line)
        .bg(p.canvas)
        .child(header);

    if expanded {
        panel = panel.child(div().text_color(p.text_dim).child(state.status.clone()));
        let mut list = div()
            .id("quick-fixes-list")
            .max_h(window.viewport_size().height * 0.30)
            .overflow_y_scroll()
            .track_scroll(&state.scroll)
            .pr(px(HIT_WIDTH))
            .flex()
            .flex_col();
        for (index, finding) in state.findings.iter().enumerate() {
            let can_clean = enabled && finding.target.is_some();
            let mut clean = control(("quick-fix-clean", index), "Clean…", can_clean);
            if can_clean {
                clean = clean.on_click(cx.listener(move |this, _, window, cx| {
                    this.confirm_quick_fix(index, window, cx);
                }));
            }
            #[cfg(target_os = "macos")]
            if finding.title == "iOS simulator runtimes" {
                let mut open = control("quick-fixes-open-xcode", "Open Xcode", enabled);
                if enabled {
                    open = open.on_click(cx.listener(|this, _, _, cx| this.open_xcode(cx)));
                }
                clean = open;
            }
            list = list.child(row(finding.title, &finding.detail, &finding.usage).child(clean));
        }
        panel = panel.child(
            div()
                .relative()
                .child(list)
                .child(scrollbar("quick-fixes-scrollbar", state.scroll.clone())),
        );
    }
    panel.inspect_as("quick fixes")
}

fn row(title: &str, detail: &str, usage: &str) -> Div {
    let p = theme::palette();
    div()
        .flex_none()
        .flex()
        .items_center()
        .gap(px(space::ITEM_X))
        .py(px(4.0))
        .border_t_1()
        .border_color(p.line)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(div().font_weight(theme::STRONG).child(title.to_owned()))
                .child(
                    div()
                        .text_size(px(text::SMALL))
                        .text_color(p.text_dim)
                        .child(detail.to_owned()),
                ),
        )
        .child(
            div()
                .flex_none()
                .text_color(p.text_strong)
                .child(usage.to_owned()),
        )
}
