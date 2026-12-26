use gpui::{ClickEvent, Context, Div, SharedString, Stateful, div, prelude::*, px};
use ui_kit_gpui::dialog::checkbox;
use ui_kit_gpui::icons;
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::theme::{DISABLED_ALPHA, radius};
use ui_kit_gpui::widgets::quiet_button;

use crate::app::App;
use crate::flow::Filter;
use crate::project::Track;
use crate::theme::{self, text};
use crate::ui_filter_details::{Place, ROW_GAP, details};
use crate::ui_mods::CARD_PAD_X;

const ROW_PAD_Y: f32 = 2.0;
const NAME_PAD_X: f32 = 4.0;

fn header(place: Place, filter: &Filter, open: bool, cx: &mut Context<App>) -> Div {
    let Place { track, index, .. } = place;
    let pal = theme::palette();
    let name = filter.kind.name();
    let color = if filter.enabled {
        pal.text
    } else {
        pal.text_dim
    };
    let switch = checkbox(format!("filter-on-{index}"), "", filter.enabled)
        .flex_none()
        .aria_label(format!("Use {name}"))
        .on_click(cx.listener(move |app, _: &ClickEvent, _, cx| {
            app.switch_filter(track, index);
            cx.notify();
        }))
        .inspect_as(SharedString::from(format!("filter switch \"{name}\"")));
    let chevron = if open {
        icons::chevron_down(pal.text_dim)
    } else {
        icons::chevron(pal.text_dim)
    };
    let summary = theme::label(filter.kind.summary(), text::SMALL, pal.text_dim)
        .flex_none()
        .when(!filter.enabled, |d| d.opacity(DISABLED_ALPHA));
    let heading = quiet_button(("filter-open", index), name, true)
        .flex_1()
        .min_w_0()
        .px(px(NAME_PAD_X))
        .text_color(color)
        .aria_expanded(open)
        .child(div().flex_1())
        .child(summary)
        .child(chevron)
        .on_click(cx.listener(move |app, _: &ClickEvent, _, cx| {
            app.ui.cards.toggle(track, index);
            cx.notify();
        }));
    div().flex().items_center().child(switch).child(heading)
}

pub fn list(app: &App, track: &Track, cx: &mut Context<App>) -> Stateful<Div> {
    let filters = app.filters_of(track);
    let mut list = div()
        .id("filters")
        .flex()
        .flex_col()
        .gap(px(ROW_GAP))
        .min_h_0()
        .overflow_y_scroll()
        .track_scroll(&app.ui.cards.scroll);
    for (index, filter) in filters.iter().enumerate() {
        let place = Place {
            track: track.id,
            index,
            count: filters.len(),
        };
        let open = app.ui.cards.is_open(track.id, index);
        let body = open.then(|| details(app, place, &filter.kind, cx));
        let name = filter.kind.name();
        list = list.child(
            div()
                .flex()
                .flex_none()
                .flex_col()
                .bg(theme::palette().popover)
                .border_1()
                .border_color(theme::palette().line)
                .rounded(px(radius::CARD))
                .pl(px(CARD_PAD_X))
                .pr(px(ROW_GAP))
                .py(px(ROW_PAD_Y))
                .child(header(place, filter, open, cx))
                .children(body)
                .inspect_as(SharedString::from(format!("filter \"{name}\""))),
        );
    }
    list
}
