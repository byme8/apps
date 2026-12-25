use gpui::{Anchor, AnyElement, Context, Div, Role, Window, anchored, div, point, prelude::*, px};
use ui_kit_gpui::dialog::{POPOVER_GAP, popover_panel};
use ui_kit_gpui::dialog_focus::{DialogAccept, DialogCancel};
use ui_kit_gpui::focus::focus_home;
use ui_kit_gpui::theme::{palette, space, text};
use ui_kit_gpui::{icons, menu, motion};

use super::agents::Agents;
use super::column::Shape;
use super::{ModelPicker, Pane, Side};
use crate::server::event::ConfigOption;

const WIDTH: f32 = 508.0;
const EFFORT_WIDTH: f32 = 192.0;
const COLUMNS_HEIGHT: f32 = 346.0;
const HEAD_HEIGHT: f32 = 35.0;
const WINDOW_MARGIN: f32 = 8.0;
const SEARCH_GLYPH: char = '\u{E30C}';
const SEARCH_GLYPH_SIZE: f32 = 16.0;
const SEARCH_GAP: f32 = 4.0;
const HEAD_LINE: f32 = 20.0;

fn column() -> Div {
    div().h_full().min_w_0().min_h_0().flex().flex_col()
}

fn head() -> Div {
    div()
        .flex_none()
        .mx(px(space::INSET_PAD))
        .mt(px(space::INSET_PAD_Y))
        .h(px(HEAD_HEIGHT))
        .pb(px(space::MENU_MARGIN))
        .flex()
        .items_center()
        .gap(px(space::ITEM_X))
        .border_b_1()
        .border_color(palette().line)
        .text_size(px(text::READING))
        .line_height(px(HEAD_LINE))
        .text_color(palette().text_dim)
}

impl ModelPicker {
    pub fn is_model_lit(&self, query: &str, window: &Window) -> bool {
        let is_chosen = self.models.cursor.is_some() || !query.is_empty();
        is_chosen || self.models.focus.is_focused(window)
    }

    fn models_column(&self, agents: &Agents, window: &Window, cx: &mut Context<Pane>) -> Div {
        let p = palette();
        let query = self.query(cx);
        let is_typing = self.search.read(cx).is_focused(window);
        let is_lit = self.side(window, cx) == Some(Side::Models);
        let is_lit = is_lit && self.is_model_lit(&query, window);
        let mark = icons::glyph(SEARCH_GLYPH, SEARCH_GLYPH_SIZE, p.icon_dim, cx);
        let search = head()
            .when(is_typing, |head| head.border_color(p.primary))
            .gap(px(SEARCH_GAP))
            .child(mark)
            .child(div().flex_1().min_w_0().child(self.search.clone()));
        let shape = Shape {
            side: Side::Models,
            label: agents.label(),
            is_searched: !query.is_empty(),
            is_lit,
            blocked: agents.blocked(),
        };
        let lines = agents.models(&self.order, &query);
        let list = self.models.render(&shape, &lines, cx);
        column().flex_1().child(search).child(list)
    }

    fn effort_column(
        &self,
        option: &ConfigOption,
        agents: &Agents,
        window: &Window,
        cx: &mut Context<Pane>,
    ) -> Div {
        let model = agents.own.models.map(|models| {
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_right()
                .text_size(px(text::SMALL))
                .child(models.current_name().to_string())
        });
        let name = div().min_w_0().truncate().child(option.name.clone());
        let name = head().child(name).children(model);
        let shape = Shape {
            side: Side::Effort,
            label: &option.name,
            is_searched: false,
            is_lit: self.effort.focus.is_focused(window),
            blocked: None,
        };
        let list = self.effort.render(&shape, &agents.efforts(), cx);
        column()
            .map(|column| match agents.has_models() {
                true => column
                    .flex_none()
                    .w(px(EFFORT_WIDTH))
                    .border_l_1()
                    .border_color(palette().line),
                false => column.flex_1(),
            })
            .child(name)
            .child(list)
    }

    fn columns(&self, agents: &Agents, window: &Window, cx: &mut Context<Pane>) -> Div {
        let has_models = agents.has_models();
        let left = has_models.then(|| self.models_column(agents, window, cx));
        let effort = agents.own.effort;
        let right = effort.map(|effort| self.effort_column(effort, agents, window, cx));
        div()
            .h(px(COLUMNS_HEIGHT))
            .flex_initial()
            .min_h_0()
            .flex()
            .children(left)
            .children(right)
    }

    fn panel(&self, agents: &Agents, window: &Window, cx: &mut Context<Pane>) -> AnyElement {
        let offer = &agents.own;
        let room =
            window.viewport_size() - gpui::size(px(2.0 * WINDOW_MARGIN), px(2.0 * WINDOW_MARGIN));
        let width = px(WIDTH).min(room.width);
        let has_columns = agents.has_models() || offer.effort.is_some();
        let columns = has_columns.then(|| self.columns(agents, window, cx));
        let foot = offer.has_foot().then(|| {
            let foot = self.foot.render(offer, cx);
            foot.when(has_columns, |foot| {
                foot.border_t_1().border_color(palette().line)
            })
        });
        let panel = popover_panel()
            .p_0()
            .max_w(width)
            .max_h(room.height)
            .map(|panel| match has_columns {
                true => panel.w(width),
                false => panel.w_auto(),
            })
            .id("options-picker")
            .role(Role::Dialog)
            .aria_label("Options")
            .track_focus(&self.root)
            .on_key_down(cx.listener(Pane::option_key))
            .children(columns)
            .children(foot);
        focus_home(panel, &self.home(agents, cx)).into_any_element()
    }
}

impl Pane {
    pub(in crate::ui::pane) fn options_layer(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        self.sync_options(window, cx);
        let picker = self.options.picker.as_ref()?;
        let anchor = self.options.anchor.get()?;
        let shown = motion::ease(picker.opened.elapsed().as_secs_f64(), menu::FADE);
        if shown < 1.0 {
            window.request_animation_frame();
        }
        let others = &self.options.others;
        let agents = Agents::of(&self.thread, self.harness.as_ref(), others);
        let panel = anchored()
            .anchor(Anchor::BottomRight)
            .attach(anchor, Anchor::TopRight)
            .offset(point(px(0.0), px(-POPOVER_GAP)))
            .snap_to_window_with_margin(px(WINDOW_MARGIN))
            .child(
                div()
                    .opacity(shown)
                    .child(picker.panel(&agents, window, cx)),
            );
        let outside = div()
            .id("options-outside")
            .absolute()
            .inset_0()
            .occlude()
            .on_click(cx.listener(|pane, _, window, cx| pane.close_options(window, cx)));
        let layer = div()
            .id("options-layer")
            .absolute()
            .inset_0()
            .child(outside)
            .child(panel)
            .children(picker.foot.menu());
        let accept = cx.listener(|pane, _: &DialogAccept, window, cx| pane.pick_lit(window, cx));
        let cancel =
            cx.listener(|pane, _: &DialogCancel, window, cx| pane.close_options(window, cx));
        let layer = picker.focus.scope_with_default(layer, accept, cancel);
        Some(layer.into_any_element())
    }
}
