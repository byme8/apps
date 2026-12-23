use gpui::{
    ClickEvent, Context, Div, MouseButton, MouseDownEvent, Rgba, Role, Window, div, prelude::*, px,
};
use ui_kit_gpui::columns::ROW_HEIGHT;
use ui_kit_gpui::icons;
use ui_kit_gpui::theme::{palette, series};

use super::apps::Apps;
use super::legend_row::{Line, header_row, line_row};
use super::list::select_fill;
use super::units::bytes_text;
use crate::format;
use crate::shell::Shell;

pub const LEGEND_ROW_HEIGHT: f32 = ROW_HEIGHT;
pub const LEGEND_PAD_X: f32 = 6.0;
pub const LEGEND_GAP: f32 = 8.0;
pub const LEGEND_SWATCH: f32 = 10.0;
pub const LEGEND_INDENT: f32 = LEGEND_SWATCH + LEGEND_GAP;
pub const COUNT_WIDTH: f32 = 96.0;
pub const SIZE_WIDTH: f32 = 80.0;
pub const SHARE_WIDTH: f32 = 52.0;
pub const LEGEND_SWATCH_RADIUS: f32 = 2.0;
const PARTS: usize = 100_000;

pub fn band_color(i: usize, other: bool) -> Rgba {
    if other {
        series().other
    } else {
        series().color(i)
    }
}

fn apps_count(n: usize) -> String {
    format!("{n} app{}", if n == 1 { "" } else { "s" })
}

fn share(part: u64, total: u64) -> String {
    format!("{:.0} %", part as f64 / total.max(1) as f64 * 100.0)
}

impl Shell {
    pub fn apps_legend(
        &self,
        apps: &Apps,
        measure: &'static str,
        probed: Option<usize>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let p = palette();
        let fill = select_fill(self.focus.is_focused(window));
        let series = apps.series();
        let lit = probed
            .and_then(|b| series.get(b).map(|s| s.key()))
            .or_else(|| self.perf.legend_hover.clone());
        let mut rows = div()
            .id("apps-legend")
            .role(Role::List)
            .aria_label("Applications")
            .flex()
            .flex_col();
        for (i, s) in series.iter().enumerate() {
            let other = s.other;
            let (count, bytes, children): (String, u64, Vec<Line>) = if other {
                let list: Vec<_> = apps.others_now().collect();
                let lines = list
                    .iter()
                    .map(|a| Line {
                        name: a.name.clone(),
                        count: format::count(a.processes.len()),
                        bytes: a.total,
                        share: Some(share(a.total, apps.used)),
                    })
                    .collect();
                (
                    apps_count(list.len()),
                    list.iter().map(|a| a.total).sum(),
                    lines,
                )
            } else {
                match apps.now.iter().find(|a| a.name == s.name) {
                    Some(a) => (
                        format::count(a.processes.len()),
                        a.total,
                        a.processes
                            .iter()
                            .map(|r| Line {
                                name: format!("PID {}", r.pid).into(),
                                count: r.extra.map_or_else(String::new, |shared| {
                                    format!("shared {}", bytes_text(shared as f64))
                                }),
                                bytes: r.value,
                                share: None,
                            })
                            .collect(),
                    ),
                    None => (format::count(0), 0, Vec::new()),
                }
            };
            let key = s.key();
            let open = self.perf.expanded.contains(&key);
            let selected = self.perf.legend_selected.as_ref() == Some(&key);
            let is_lit = lit.as_ref() == Some(&key);
            let bright = is_lit || selected;
            let chevron_color = if bright { p.text_strong } else { p.line_strong };
            let chevron = div()
                .flex_none()
                .flex()
                .items_center()
                .size(px(icons::ICON_BOX))
                .when(!children.is_empty(), |d| {
                    d.child(if open {
                        icons::chevron_down(chevron_color).into_any_element()
                    } else {
                        icons::chevron(chevron_color).into_any_element()
                    })
                });
            let hover_key = key.clone();
            let menu_key = key.clone();
            let swatch = div()
                .flex_none()
                .size(px(LEGEND_SWATCH))
                .rounded(px(LEGEND_SWATCH_RADIUS))
                .bg(band_color(s.slot, other));
            let row = line_row(
                ("app", i),
                0,
                vec![chevron.into_any_element(), swatch.into_any_element()],
                Line {
                    name: s.name.clone(),
                    count,
                    bytes,
                    share: Some(share(bytes, apps.used)),
                },
                apps.unit,
                bright,
            )
            .debug_selector({
                let name = s.name.clone();
                move || format!("legend {name}")
            })
            .aria_expanded(open)
            .aria_selected(selected)
            .cursor_pointer()
            .when(is_lit, |r| r.bg(p.control_hover).text_color(p.text_strong))
            .when(selected, |r| r.bg(fill))
            .on_hover(cx.listener(move |shell, hovered: &bool, _, cx| {
                let current = shell.perf.legend_hover.as_ref() == Some(&hover_key);
                if *hovered || current {
                    shell.perf.legend_hover = hovered.then(|| hover_key.clone());
                    cx.notify();
                }
            }))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |shell, e: &MouseDownEvent, window, cx| {
                    cx.stop_propagation();
                    shell.open_app_menu(menu_key.clone(), e.position, window, cx);
                }),
            )
            .on_click(cx.listener(move |shell, _: &ClickEvent, window, cx| {
                shell.perf.legend_selected = Some(key.clone());
                shell.perf.toggle_band(&key);
                shell.focus_table(window, cx);
            }));
            rows = rows.child(row);
            if open {
                rows = rows.children(children.into_iter().enumerate().map(|(j, l)| {
                    let spacer = div().flex_none().size(px(icons::ICON_BOX));
                    line_row(
                        ("app-part", i * PARTS + j),
                        1,
                        vec![spacer.into_any_element()],
                        l,
                        apps.unit,
                        false,
                    )
                }));
            }
        }
        div()
            .mx(px(-LEGEND_PAD_X))
            .child(header_row(measure))
            .child(rows)
    }
}
