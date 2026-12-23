use gpui::{App, Context, Div, Entity, SharedString, Stateful, Window, div, prelude::*, px};
use ui_kit_gpui::icons;
use ui_kit_gpui::number_field::NumberField;
use ui_kit_gpui::theme::{palette, radius, space};
use ui_kit_gpui::widgets::{Segment, button, labelled, segmented};

use super::Console;
use super::parts::{Look, Why, chosen, gated, heading, press, small, strong, wrapping_row};
use crate::server::manual::{Control, Group, ScenarioInfo, Speed};
use crate::ui::pane::by_hand::ByHand;
use crate::ui::pressable::pressable;

const GROUPS: [Group; 6] = [
    Group::Replies,
    Group::Tools,
    Group::Requests,
    Group::Failures,
    Group::Threads,
    Group::Saved,
];
const SPEEDS: [Speed; 3] = [Speed::Slow, Speed::Real, Speed::Fast];
const MOST_STEPS: f64 = 99.0;
const STEPS_PER_POINT: f64 = 0.1;
const HOLD_WIDTH: f32 = 56.0;
const NEVER: &str = "Off";

pub struct Scenarios {
    pub list: Vec<ScenarioInfo>,
    pub speed: Speed,
    open: Vec<Group>,
    hold: Entity<NumberField>,
}

fn name_of(group: Group) -> &'static str {
    match group {
        Group::Replies => "Replies",
        Group::Tools => "Tools",
        Group::Requests => "Requests",
        Group::Failures => "Failures",
        Group::Threads => "Threads",
        Group::Saved => "Saved",
    }
}

fn to_try(info: &ScenarioInfo) -> Option<&'static str> {
    if info.group != Group::Threads {
        return None;
    }
    match info.name.as_str() {
        "steps" => Some(
            "Try: steer a message into it. Begin the message with late to have it read as the next turn, or with drop to have it left unread.",
        ),
        "commands" => Some("Try: type / in Harness before and after it."),
        "history" => Some("Try: restart Harness, then open the thread again."),
        "gone" => Some("Try: restart Harness, then open the thread again. It cannot go on."),
        _ => None,
    }
}

fn shown_hold(steps: f64) -> String {
    if steps < 1.0 {
        NEVER.to_string()
    } else {
        format!("{steps:.0}")
    }
}

fn read_hold(written: &str) -> Option<f64> {
    let written = written.trim();
    if written.eq_ignore_ascii_case(NEVER) {
        return Some(0.0);
    }
    written.parse::<u32>().ok().map(f64::from)
}

impl Scenarios {
    pub fn new(window: &mut Window, cx: &mut Context<Console>) -> Self {
        let hold = cx.new(|cx| {
            NumberField::new(
                0.0,
                0.0..=MOST_STEPS,
                STEPS_PER_POINT,
                shown_hold,
                read_hold,
                window,
                cx,
            )
            .with_label("Pause after this many steps")
        });
        Self {
            list: Vec::new(),
            speed: Speed::Real,
            open: Vec::new(),
            hold,
        }
    }

    fn hold(&self, cx: &App) -> Option<u32> {
        let steps = self.hold.read(cx).value().round() as u32;
        (steps > 0).then_some(steps)
    }

    pub fn unfold(&mut self, group: Group) {
        if !self.open.contains(&group) {
            self.open.push(group);
        }
    }

    fn toggle(&mut self, group: Group) {
        if self.open.contains(&group) {
            self.open.retain(|open| *open != group);
        } else {
            self.open.push(group);
        }
    }
}

impl Console {
    fn play(&mut self, name: &str, cx: &mut Context<Self>) {
        self.desk_mut().refused = None;
        let (speed, hold) = (self.scenarios.speed, self.scenarios.hold(cx));
        self.note(format!("You played {name}."));
        let play = ByHand::Play {
            scenario: name.to_string(),
            speed,
            hold,
        };
        self.shell.update(cx, |shell, cx| shell.by_hand(play, cx));
        cx.notify();
    }

    fn playback_controls(&self, cx: &Context<Self>) -> Div {
        let speed = SPEEDS.iter().position(|s| *s == self.scenarios.speed);
        let speeds = segmented(
            "speed",
            ["Slow", "Real", "Fast"].map(Segment::new),
            speed.unwrap_or(1),
            chosen(cx, |console, at| {
                if let Some(speed) = SPEEDS.get(at) {
                    console.scenarios.speed = *speed;
                }
            }),
        );
        let pair = || div().flex().items_center().gap(px(space::ITEM_X));
        let field = div().w(px(HOLD_WIDTH)).child(self.scenarios.hold.clone());
        let hold = pair()
            .child(small("Pause after"))
            .child(field)
            .child(small("steps"));
        wrapping_row()
            .justify_between()
            .child(pair().child(small("Speed")).child(speeds))
            .child(hold)
    }

    fn paused_controls(&self, cx: &Context<Self>) -> Option<Div> {
        let control = |id: &'static str, label: &'static str, control: Control| {
            press(Look::Plain, id, label, None, cx, move |console, _, cx| {
                console.control(control, cx);
            })
        };
        self.desk().state.paused.then(|| {
            wrapping_row()
                .child(control("next-step", "Next step", Control::Next))
                .child(control("go-on", "Continue", Control::Continue))
                .child(control("take-over", "Take over", Control::TakeOver))
        })
    }

    fn group_row(&self, group: Group, count: usize, cx: &Context<Self>) -> Stateful<Div> {
        let p = palette();
        let name = name_of(group);
        let is_open = self.scenarios.open.contains(&group);
        let mark = if is_open {
            icons::chevron_down(p.text_dim)
        } else {
            icons::chevron(p.text_dim)
        };
        pressable(div().id(name), name)
            .aria_expanded(is_open)
            .flex()
            .items_center()
            .gap(px(space::ITEM_Y))
            .h(px(space::CONTROL_HEIGHT))
            .px(px(space::ITEM_Y))
            .rounded(px(radius::ROW))
            .hover(move |s| s.bg(p.control_hover))
            .child(mark)
            .child(strong(name))
            .child(small(count.to_string()))
            .on_click(cx.listener(move |console, _, _, cx| {
                console.scenarios.toggle(group);
                cx.notify();
            }))
    }

    fn scenario_row(&self, info: &ScenarioInfo, why: Why, cx: &Context<Self>) -> Stateful<Div> {
        let p = palette();
        let name = info.name.clone();
        let id = format!("play-{name}");
        let play = labelled(
            button(SharedString::from(id), "Play", why.is_none()),
            format!("Play {name}"),
        );
        let play = gated(play, why, cx, move |console, _, cx| console.play(&name, cx));
        div()
            .id(SharedString::from(format!("scenario-{}", info.name)))
            .flex()
            .items_center()
            .gap(px(space::INSET_PAD))
            .pl(px(space::WINDOW_MARGIN))
            .pr(px(space::ITEM_Y))
            .py(px(space::MENU_MARGIN))
            .rounded(px(radius::ROW))
            .hover(move |s| s.bg(p.control_hover))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(strong(info.name.clone()))
                    .child(small(info.about.clone()))
                    .children(to_try(info).map(small)),
            )
            .child(play)
    }

    pub fn scenario_section(&self, cx: &Context<Self>) -> Div {
        let why = self.why_not_play();
        let mut groups = div().flex().flex_col();
        for group in GROUPS {
            let of_group = || self.scenarios.list.iter().filter(|s| s.group == group);
            let count = of_group().count();
            groups = groups.child(self.group_row(group, count, cx));
            if !self.scenarios.open.contains(&group) {
                continue;
            }
            if count == 0 && group == Group::Saved {
                let hint = "Do something by hand, then press Save as scenario in the log.";
                groups = groups.child(small(hint).pl(px(space::WINDOW_MARGIN)));
            }
            groups = groups.children(of_group().map(|info| self.scenario_row(info, why, cx)));
        }
        div()
            .flex()
            .flex_col()
            .gap(px(space::ITEM_X))
            .child(heading("Scenarios"))
            .child(self.playback_controls(cx))
            .children(self.paused_controls(cx))
            .child(groups)
    }
}
