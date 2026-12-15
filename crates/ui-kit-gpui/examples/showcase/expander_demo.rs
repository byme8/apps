use gpui::{AnyElement, Context, IntoElement, Window, div, prelude::*, px};
use ui_kit_gpui::expander::{
    Expander, ExpanderHeading, ExpanderSize, ExpanderState, expander_stack,
};
use ui_kit_gpui::split::SplitSize;
use ui_kit_gpui::theme::palette;
use ui_kit_gpui::widgets::{Segment, segmented};

use crate::Showcase;
use crate::page::page;

const WIDTHS: [f32; COLUMNS] = [280.0, 240.0, 240.0, 240.0];
const COLUMNS: usize = 4;
const HEIGHT: f32 = 520.0;

pub struct Demo {
    stacks: [ExpanderState; COLUMNS],
    open: [[bool; 3]; COLUMNS],
    tab: usize,
}

fn stack() -> ExpanderState {
    ExpanderState::new(&[
        ExpanderSize {
            height: SplitSize::Fixed(150.0),
            min: 80.0,
        },
        ExpanderSize {
            height: SplitSize::Ratio(0.4),
            min: 110.0,
        },
        ExpanderSize {
            height: SplitSize::Ratio(1.0),
            min: 160.0,
        },
    ])
}

impl Default for Demo {
    fn default() -> Self {
        let open = [
            [true; 3],
            [true, false, true],
            [false, true, false],
            [false; 3],
        ];
        Self {
            stacks: std::array::from_fn(|_| stack()),
            open,
            tab: 1,
        }
    }
}

fn rows(name: &str, n: usize) -> AnyElement {
    let p = palette();
    let rows = (1..=n).map(|i| div().text_color(p.text_dim).child(format!("{name} {i}")));
    div()
        .flex()
        .flex_col()
        .gap(px(4.0))
        .p(px(12.0))
        .children(rows)
        .into_any_element()
}

fn column(s: &Showcase, at: usize, cx: &mut Context<Showcase>) -> impl IntoElement + use<> {
    let open = s.expander.open[at];
    let body = |i: usize, name: &str, n: usize| open[i].then(|| rows(name, n));
    let title = |name: &'static str, count: &'static str| ExpanderHeading::Title {
        name: name.into(),
        count: count.into(),
    };
    let tab = cx.entity().downgrade();
    let labels = ["History", "Changes 12", "Files"].map(Segment::new);
    let tabs = segmented(
        ("expander-tabs", at),
        labels,
        s.expander.tab,
        move |i, _, cx| {
            let _ = tab.update(cx, |s, cx| {
                s.expander.tab = i;
                cx.notify();
            });
        },
    );
    let sections = vec![
        Expander {
            heading: title("Worktrees", "4"),
            trail: None,
            body: body(0, "Worktree", 4),
        },
        Expander {
            heading: title("Branches", "9"),
            trail: None,
            body: body(1, "Branch", 9),
        },
        Expander {
            heading: ExpanderHeading::Custom {
                name: "Work".into(),
                content: tabs.into_any_element(),
            },
            trail: None,
            body: body(2, "File", 12),
        },
    ];
    let this = cx.entity().downgrade();
    let stack = expander_stack(
        ("expander-demo", at),
        &s.expander.stacks[at],
        sections,
        move |i, _, cx| {
            let _ = this.update(cx, |s, cx| {
                s.expander.open[at][i] = !s.expander.open[at][i];
                cx.notify();
            });
        },
    );
    let p = palette();
    div()
        .flex_none()
        .w(px(WIDTHS[at]))
        .h(px(HEIGHT))
        .border_1()
        .border_color(p.line)
        .bg(p.panel)
        .child(stack)
}

pub fn page_view(s: &mut Showcase, _: &mut Window, cx: &mut Context<Showcase>) -> AnyElement {
    let columns: [AnyElement; COLUMNS] =
        std::array::from_fn(|at| column(s, at, cx).into_any_element());
    page(
        "Expander stack",
        "Click a title to open or close it; drag the line between two open sections.",
    )
    .child(div().flex().gap(px(24.0)).children(columns))
    .into_any_element()
}
