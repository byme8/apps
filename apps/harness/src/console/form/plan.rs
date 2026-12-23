use gpui::{App, Context, Div, div, prelude::*, px};
use ui_kit_gpui::glyph;
use ui_kit_gpui::theme::space;
use ui_kit_gpui::widgets::{Segment, icon_button, labelled, segmented, tip};

use crate::console::Console;
use crate::console::parts::{Field, Look, chosen, line, press, text_of};
use crate::server::event::{PlanStep, StepProgress};
use crate::server::manual::Act;

const STATES: [StepProgress; 3] = [
    StepProgress::Pending,
    StepProgress::InProgress,
    StepProgress::Completed,
];
const STEPS: [(&str, StepProgress); 3] = [
    ("Read the list", StepProgress::Completed),
    ("Measure the rows again", StepProgress::InProgress),
    ("Run the tests", StepProgress::Pending),
];

struct Step {
    text: Field,
    progress: StepProgress,
}

impl Step {
    fn new((text, progress): (&'static str, StepProgress), cx: &mut Context<Console>) -> Self {
        Self {
            text: line("Step", text, cx),
            progress,
        }
    }
}

pub struct PlanForm {
    steps: Vec<Step>,
}

impl PlanForm {
    pub fn new(cx: &mut Context<Console>) -> Self {
        Self {
            steps: STEPS.into_iter().map(|step| Step::new(step, cx)).collect(),
        }
    }

    pub fn first(&self) -> Option<&Field> {
        self.steps.first().map(|step| &step.text)
    }

    pub fn act(&self, cx: &App) -> Result<Act, String> {
        let steps: Vec<PlanStep> = self
            .steps
            .iter()
            .map(|step| PlanStep {
                text: text_of(&step.text, cx).trim().to_string(),
                progress: step.progress,
            })
            .filter(|step| !step.text.is_empty())
            .collect();
        if steps.is_empty() {
            return Err("Write at least one step first.".to_string());
        }
        Ok(Act::Plan { steps })
    }

    fn step(at: usize, step: &Step, cx: &Context<Console>) -> Div {
        let state = STATES.iter().position(|known| *known == step.progress);
        let progress = segmented(
            ("step-state", at),
            ["To do", "Doing", "Done"].map(Segment::new),
            state.unwrap_or(0),
            chosen(cx, move |console, state| {
                let step = console.plan_form().and_then(|f| f.steps.get_mut(at));
                if let (Some(step), Some(progress)) = (step, STATES.get(state)) {
                    step.progress = *progress;
                }
            }),
        );
        let remove = labelled(
            icon_button(("remove-step", at), glyph::X, None, true),
            "Remove step",
        )
        .hoverable_tooltip(tip("Remove step"))
        .on_click(cx.listener(move |console, _, _, cx| {
            if let Some(form) = console.plan_form() {
                form.steps.remove(at);
            }
            cx.notify();
        }));
        div()
            .flex()
            .items_center()
            .gap(px(space::ITEM_Y))
            .child(div().flex_1().min_w_0().child(step.text.clone()))
            .child(progress)
            .child(remove)
    }

    pub fn render(&self, cx: &Context<Console>) -> Div {
        let add = press(
            Look::Quiet,
            "add-step",
            "Add a step",
            None,
            cx,
            |console, _, cx| {
                let step = Step::new(("Show the result", StepProgress::Pending), cx);
                if let Some(form) = console.plan_form() {
                    form.steps.push(step);
                }
                cx.notify();
            },
        );
        let steps = self.steps.iter().enumerate();
        div()
            .flex()
            .flex_col()
            .gap(px(space::ITEM_X))
            .children(steps.map(|(at, step)| Self::step(at, step, cx)))
            .child(div().flex().child(add))
    }
}
