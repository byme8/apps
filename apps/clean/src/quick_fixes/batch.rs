use gpui::{Context, PromptButton, PromptLevel, Window};

use super::jobs::QuickFixes;
use super::{CATEGORIES, Source, Target};

impl QuickFixes {
    pub(super) fn toggle_selection(&mut self, index: usize, cx: &mut Context<Self>) {
        let row = &mut self.rows[index];
        if !self.cleaning && row.can_clean() {
            row.selected = !row.selected;
            cx.notify();
        }
    }

    pub(super) fn selected_count(&self) -> usize {
        self.rows
            .iter()
            .filter(|row| row.selected && row.can_clean())
            .count()
    }

    pub(super) fn confirm_selection(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.cleaning || self.any_active() {
            return;
        }
        let targets: Vec<(usize, Target)> = self
            .rows
            .iter()
            .enumerate()
            .filter_map(|(index, row)| {
                if !row.selected || !row.can_clean() {
                    return None;
                }
                Some((index, row.finding.as_ref()?.target.clone()?))
            })
            .collect();
        if targets.is_empty() {
            return;
        }
        let details = targets
            .iter()
            .map(|(index, _)| {
                let category = &CATEGORIES[*index];
                format!("• {} — {}", category.title, category.detail)
            })
            .collect::<Vec<_>>()
            .join("\n");
        let prompt = window.prompt(
            PromptLevel::Warning,
            "Clean selected categories?",
            Some(&details),
            &[
                PromptButton::cancel("Cancel"),
                PromptButton::new("Clean selected"),
            ],
            cx,
        );
        self.cleaning = true;
        let executor = cx.background_executor().clone();
        cx.spawn(async move |this, cx| {
            if !matches!(prompt.await, Ok(1)) {
                let _ = this.update(cx, |this, cx| {
                    this.cleaning = false;
                    cx.notify();
                });
                return;
            }
            let other_docker: Vec<_> = if targets
                .iter()
                .any(|(index, _)| matches!(CATEGORIES[*index].source, Source::Docker(_)))
            {
                CATEGORIES
                    .iter()
                    .enumerate()
                    .filter_map(|(index, category)| {
                        (matches!(category.source, Source::Docker(_))
                            && !targets.iter().any(|(selected, _)| *selected == index))
                        .then_some(index)
                    })
                    .collect()
            } else {
                Vec::new()
            };
            let _ = this.update(cx, |this, cx| {
                for (index, _) in &targets {
                    let row = &mut this.rows[*index];
                    row.activity = Some("Waiting to clean…");
                    row.note = None;
                }
                cx.notify();
            });
            let mut outcomes = Vec::new();
            for (index, target) in targets {
                let _ = this.update(cx, |this, cx| {
                    this.rows[index].activity = Some("Cleaning…");
                    cx.notify();
                });
                let result = executor.spawn(async move { target.clean() }).await;
                let _ = this.update(cx, |this, cx| {
                    this.rows[index].activity = Some("Waiting to refresh…");
                    cx.notify();
                });
                outcomes.push((index, result));
            }
            for (index, result) in outcomes {
                let source = CATEGORIES[index].source;
                let _ = this.update(cx, |this, cx| {
                    this.rows[index].activity = Some("Refreshing usage…");
                    cx.notify();
                });
                let finding = executor.spawn(async move { source.inspect() }).await;
                let _ = this.update(cx, |this, cx| {
                    let row = &mut this.rows[index];
                    row.finding = Some(finding);
                    row.activity = None;
                    row.selected = result.is_err() && row.can_clean();
                    row.note = Some(match result {
                        Ok(()) => "Cleanup finished. Usage refreshed.".into(),
                        Err(error) => format!("Could not finish cleanup. {error}"),
                    });
                    cx.notify();
                });
            }
            let _ = this.update(cx, |this, cx| {
                this.cleaning = false;
                for index in other_docker {
                    this.check_quick_fix(index, cx);
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
}
