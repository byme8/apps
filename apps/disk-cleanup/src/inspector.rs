use gpui::{
    AnyElement, ClickEvent, Context, Div, DragMoveEvent, Empty, Rgba, Role, Window, div,
    prelude::*, px,
};

use crate::app::{Action, DiskView};
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::motion::Tween;
use ui_kit_gpui::widgets::{self, labelled, tip};
use crate::ops::{format_count, format_size};
use crate::state::{AppState, METER_TIME};
use crate::theme::{self, layout, space, text};

const KEY_LEGEND: [(&str, &str); 6] = [
    ("↑ ↓", "Move through a folder"),
    ("→  ←", "Open a folder, go back"),
    ("Backspace", "Go up one folder"),
    ("Enter", "Show in Explorer"),
    ("Double-click", "Make a folder the first column"),
    ("Shift+Del", "Delete permanently"),
];

#[derive(Default)]
pub struct InspectorUi {
    width: Option<f32>,
    share: [Option<Tween>; 2],
}

struct ResizeInspector;

pub fn render(view: &mut DiskView, window: &mut Window, cx: &mut Context<DiskView>) -> AnyElement {
    let now = view.now();
    if view.state.tree.is_none() {
        return div().into_any_element();
    }
    let width = clamp_width(
        view.inspector.width.unwrap_or(layout::INSPECTOR_WIDTH),
        window,
    );
    let body = body(&view.state, &mut view.inspector, now, window, cx);
    div()
        .id("inspector")
        .relative()
        .flex_none()
        .w(px(width))
        .h_full()
        .bg(theme::palette().panel)
        .border_l_1()
        .border_color(theme::palette().line)
        .on_drag_move::<ResizeInspector>(cx.listener(|this, e: &DragMoveEvent<ResizeInspector>, window, cx| {
            let wanted = f32::from(window.viewport_size().width - e.event.position.x);
            this.inspector.width = Some(clamp_width(wanted, window));
            cx.notify();
        }))
        .child(
            div()
                .id("inspector-scroll")
                .size_full()
                .overflow_y_scroll()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .min_h_full()
                        .p(px(layout::INSPECTOR_PAD))
                        .child(body)
                        .child(div().flex_1())
                        .child(legend().inspect_as("key legend")),
                ),
        )
        .child(
            div()
                .id("inspector-resize")
                .absolute()
                .left(px(-3.0))
                .top_0()
                .h_full()
                .w(px(6.0))
                .occlude()
                .cursor_col_resize()
                .on_drag(ResizeInspector, |_, _, _, cx| cx.new(|_| Empty)),
        )
        .inspect_as("inspector")
        .into_any_element()
}

fn clamp_width(width: f32, window: &Window) -> f32 {
    let viewport = f32::from(window.viewport_size().width);
    let max = (viewport - layout::COL_WIDTH).max(layout::INSPECTOR_MIN_WIDTH);
    width.clamp(layout::INSPECTOR_MIN_WIDTH, max)
}

fn body(
    s: &AppState,
    ui: &mut InspectorUi,
    now: f64,
    window: &mut Window,
    cx: &mut Context<DiskView>,
) -> Div {
    let tree = s.tree.as_ref().expect("inspector needs a tree");
    let id = s.target();
    let node = tree.get(id);
    let busy = s.busy();
    let path = tree.path(id).display().to_string();
    let is_marked = s.marked.contains(&id);
    let name = if node.parent.is_none() {
        path.clone()
    } else {
        node.name.clone()
    };

    let mut col = div()
        .flex()
        .flex_col()
        .gap(px(space::ITEM_Y))
        .child(
            div()
                .text_size(px(text::HEADING))
                .font_weight(theme::STRONG)
                .text_color(theme::palette().text_strong)
                .child(name)
                .inspect_as("inspector name"),
        )
        .child(small(path, theme::palette().text_dim).inspect_as("inspector path"))
        .child(
            widgets::big_value(&format_size(node.size), 40.0, 18.0)
                .mt(px(12.0))
                .inspect_as("inspector big value"),
        )
        .child(
            small(format!("{} bytes", format_count(node.size)), theme::palette().text_dim)
                .inspect_as("inspector bytes"),
        );

    if let Some(p) = node.parent {
        let hue = if is_marked { theme::palette().danger } else { theme::palette().accent };
        let parent = tree.get(p);
        let parent_name = if parent.parent.is_none() {
            tree.root_path.display().to_string()
        } else {
            parent.name.clone()
        };
        let mut shares = div().flex().flex_col().mt(px(12.0));
        let rows = [
            Some((format!("of {parent_name}"), parent.size)),
            (p != tree.root).then(|| ("of everything scanned".to_owned(), tree.get(tree.root).size)),
        ];
        for (slot, row) in rows.into_iter().enumerate() {
            let Some((label, whole)) = row else { continue };
            if whole == 0 {
                continue;
            }
            let frac = node.size as f64 / whole as f64;
            let tween = ui.share[slot].get_or_insert_with(|| Tween::new(frac, METER_TIME));
            tween.set(frac, now);
            if tween.moving(now) {
                window.request_animation_frame();
            }
            shares = shares.child(share_row(label, frac, tween.value(now) as f32, hue));
        }
        col = col.child(shares.inspect_as("inspector shares"));
    }

    let mut facts: Vec<(&str, String)> = Vec::new();
    if node.is_dir {
        facts.push(("Files", format_count(node.files)));
        facts.push(("Folders", format_count(node.dirs)));
    }
    if let Some(m) = node.modified {
        let dt: chrono::DateTime<chrono::Local> = m.into();
        facts.push(("Modified", dt.format("%Y-%m-%d %H:%M").to_string()));
    }
    if !facts.is_empty() {
        let fact_col = |cells: Vec<Div>| div().flex().flex_col().gap(px(4.0)).children(cells);
        let cell = |s: String, color: Rgba| {
            div().h(px(18.0)).flex().items_center().text_color(color).child(s)
        };
        col = col.child(
            div()
                .flex()
                .gap(px(18.0))
                .child(fact_col(
                    facts.iter().map(|(k, _)| cell((*k).to_owned(), theme::palette().text_dim)).collect(),
                ))
                .child(fact_col(
                    facts.into_iter().map(|(_, v)| cell(v, theme::palette().text)).collect(),
                ))
                .inspect_as("inspector details"),
        );
    }
    if node.error {
        col = col.child(
            div()
                .text_color(theme::palette().danger_text)
                .child("Part of this folder could not be read, so it may be larger.")
                .inspect_as("inspector unreadable"),
        );
    }

    if node.parent.is_some() {
        let mark = if is_marked { "Unmark" } else { "Mark for removal" };
        let mark_button = widgets::shortcut_button("inspector-mark", mark, "Space", true)
            .aria_keyshortcuts("Space")
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.dispatch(Action::ToggleMark(id), cx)
            }));
        let mut bin = widgets::shortcut_button("inspector-bin", "Move to Recycle Bin…", "Del", !busy)
            .aria_keyshortcuts("Delete");
        if !busy {
            bin = bin.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.dispatch(Action::Delete(vec![id], false), cx)
            }));
        }
        col = col.child(
            div()
                .flex()
                .flex_col()
                .gap(px(space::ITEM_Y))
                .mt(px(12.0))
                .child(labelled(mark_button, mark))
                .child(labelled(bin, "Move to Recycle Bin…"))
                .inspect_as("inspector actions"),
        );
    }

    let open = widgets::quiet_button("inspector-open", "Open", true).on_click(cx.listener(
        move |this, _: &ClickEvent, _, cx| this.dispatch(Action::Open(id), cx),
    ));
    let reveal = widgets::quiet_button("inspector-reveal", "Show in Explorer", true).on_click(
        cx.listener(move |this, _: &ClickEvent, _, cx| this.dispatch(Action::Reveal(id), cx)),
    );
    let mut quiet = div()
        .flex()
        .flex_wrap()
        .gap_x(px(space::ITEM_X))
        .child(labelled(open, "Open"))
        .child(labelled(reveal, "Show in Explorer"));
    if node.is_dir {
        let mut rescan = widgets::quiet_button("inspector-rescan", "Rescan", !busy);
        if !busy {
            rescan = rescan.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.dispatch(Action::Rescan(id), cx)
            }));
        }
        quiet = quiet.child(labelled(rescan, "Rescan"));
    }
    col.child(quiet.inspect_as("inspector links"))
        .child(separator().mt(px(8.0)))
        .child(marked_list(s, busy, cx).inspect_as("marked list"))
}

fn marked_list(s: &AppState, busy: bool, cx: &mut Context<DiskView>) -> Div {
    let tree = s.tree.as_ref().expect("inspector needs a tree");
    let marked = s.marked_sorted();
    let heading = || div().text_size(px(text::SECTION)).font_weight(theme::STRONG);
    let mut header = div()
        .flex()
        .items_center()
        .justify_between()
        .child(heading().text_color(theme::palette().text_strong).child("Marked for removal"));
    if !marked.is_empty() {
        header = header.child(heading().text_color(theme::palette().danger).child(format_size(s.marked_total())));
    }
    let col = div().flex().flex_col().gap(px(space::ITEM_Y)).mt(px(4.0)).child(header);
    if marked.is_empty() {
        return col.child(div().text_color(theme::palette().text_dim).child(
            "Nothing marked yet. Press Space on an item to collect it here, \
             then remove everything in one go.",
        ));
    }

    let n = marked.len();
    let label = format!("Move {n} item{} to Recycle Bin…", if n == 1 { "" } else { "s" });
    let mut primary = widgets::primary_button("marked-delete", label.clone(), theme::palette().accent, !busy);
    if !busy {
        let items = marked.clone();
        primary = primary.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
            this.dispatch(Action::Delete(items.clone(), false), cx)
        }));
    }
    primary = primary.debug_selector(|| "marked delete".into());
    let clear = widgets::button("marked-clear", "Clear", true).on_click(cx.listener(
        |this, _: &ClickEvent, _, cx| this.dispatch(Action::ClearMarked, cx),
    ));
    let mut list = div()
        .id("marked-list")
        .flex()
        .flex_col()
        .gap(px(space::ITEM_Y))
        .mt(px(2.0))
        .role(Role::List)
        .aria_label("Marked for removal");
    for &m in &marked {
        let item = tree.get(m);
        let name = div()
            .id(("marked-name", m))
            .flex_1()
            .min_w_0()
            .truncate()
            .cursor_pointer()
            .text_color(theme::palette().text)
            .hover(|st| st.text_color(theme::palette().text_strong))
            .tooltip(tip(tree.path(m).display().to_string()))
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.dispatch(Action::GoTo(m), cx)
            }))
            .child(item.name.clone());
        let unmark = div()
            .id(("marked-unmark", m))
            .flex_none()
            .px(px(4.0))
            .cursor_pointer()
            .text_size(px(16.0))
            .text_color(theme::palette().text_dim)
            .hover(|st| st.text_color(theme::palette().text_strong))
            .tooltip(tip("Unmark"))
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.dispatch(Action::ToggleMark(m), cx)
            }))
            .child("×");
        list = list.child(
            div()
                .id(("marked-item", m))
                .role(Role::ListItem)
                .aria_label(item.name.clone())
                .flex()
                .items_center()
                .gap(px(space::ITEM_X))
                .h(px(24.0))
                .opacity(s.mark_progress(m))
                .child(labelled(name, item.name.clone()))
                .child(div().flex_none().text_color(theme::palette().text_dim).child(format_size(item.size)))
                .child(labelled(unmark, format!("Unmark {}", item.name))),
        );
    }
    col.child(
        div()
            .flex()
            .items_center()
            .gap(px(space::ITEM_X))
            .child(labelled(primary, label))
            .child(labelled(clear, "Clear")),
    )
    .child(list)
}

fn share_row(label: String, frac: f64, level: f32, hue: Rgba) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(space::ITEM_Y))
        .mb(px(12.0))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(space::ITEM_X))
                .h(px(20.0))
                .child(div().min_w_0().truncate().text_color(theme::palette().text_dim).child(label))
                .child(div().flex_none().child(format!("{:.1}%", frac * 100.0))),
        )
        .child(widgets::meter(level, hue))
}

fn legend() -> Div {
    div()
        .flex()
        .flex_col()
        .flex_none()
        .min_h(px(layout::KEYS_HEIGHT))
        .pt(px(26.0))
        .gap(px(12.0))
        .child(separator())
        .child(widgets::key_legend(&KEY_LEGEND))
}

fn separator() -> Div {
    div().flex_none().h(px(1.0)).bg(theme::palette().line)
}

fn small(s: String, color: Rgba) -> Div {
    div().text_size(px(text::SMALL)).text_color(color).child(s)
}
