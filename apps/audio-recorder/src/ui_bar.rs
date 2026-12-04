use gpui::{
    AnyElement, ClickEvent, Context, ElementId, Rgba, Stateful, Window, div, prelude::*, px,
};
use ui_kit_gpui::chrome as kit;
use ui_kit_gpui::glyph;
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::theme::space;
use ui_kit_gpui::widgets::{divider, icon_button, labelled, tip};

use crate::app::{Action, App, Target};
use crate::theme::{self, text};
use crate::ui_mic::{level, microphone};

const APP_NAME: &str = "Audio Recorder";
const PROJECT_GAP: f32 = 12.0;
const STATUS_PAD_X: f32 = 14.0;
const STATUS_PAD_Y: f32 = 5.0;
const STATUS_ROW: f32 = 28.0;

pub fn icon_with(
    id: impl Into<ElementId>,
    glyph: char,
    color: Option<Rgba>,
    tip_text: &str,
    enabled: bool,
    cx: &mut Context<App>,
    f: impl Fn(&mut App, &mut Window, &mut Context<App>) + 'static,
) -> Stateful<gpui::Div> {
    let name = tip_text.split("   ").next().unwrap_or(tip_text).to_owned();
    let b =
        labelled(icon_button(id, glyph, color, enabled), name).tooltip(tip(tip_text.to_owned()));
    if !enabled {
        return b;
    }
    b.on_click(cx.listener(move |app, _: &ClickEvent, window, cx| {
        cx.stop_propagation();
        f(app, window, cx);
        cx.notify();
    }))
}

pub fn icon(
    id: impl Into<ElementId>,
    glyph: char,
    color: Option<Rgba>,
    tip_text: &str,
    enabled: bool,
    cx: &mut Context<App>,
    action: Action,
) -> Stateful<gpui::Div> {
    icon_with(
        id,
        glyph,
        color,
        tip_text,
        enabled,
        cx,
        move |app, window, cx| app.apply(action.clone(), window, cx),
    )
}

fn gap(width: f32) -> gpui::Div {
    divider().mx(px(width))
}

pub fn title(app: &App, window: &mut Window, cx: &mut Context<App>) -> AnyElement {
    let any = !app.project.tracks.is_empty();
    let pal = theme::palette();
    let project = div()
        .flex()
        .min_w_0()
        .items_center()
        .gap(px(space::ITEM_X))
        .ml(px(PROJECT_GAP))
        .child(kit::breadcrumb(&[app.project.name.as_str()]))
        .when(app.dirty, |d| {
            d.child(theme::label("unsaved", text::SMALL, pal.text_dim).flex_none())
        });
    let actions = div()
        .id("title-actions")
        .occlude()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(space::ITEM_X))
        .ml(px(PROJECT_GAP))
        .child(icon(
            "new",
            glyph::FILE_PLUS,
            None,
            "New project   Ctrl+N",
            true,
            cx,
            Action::New,
        ))
        .child(icon(
            "open",
            glyph::FOLDER_OPEN,
            None,
            "Open project   Ctrl+O",
            true,
            cx,
            Action::Open,
        ))
        .child(icon(
            "save",
            glyph::FLOPPY_DISK,
            None,
            "Save project   Ctrl+S",
            true,
            cx,
            Action::Save,
        ))
        .child(gap(2.0))
        .child(icon(
            "import",
            glyph::IMPORT,
            None,
            "Import audio files   Ctrl+I",
            true,
            cx,
            Action::Import,
        ))
        .child(icon(
            "export",
            glyph::EXPORT,
            None,
            "Export the mix   Ctrl+E",
            any,
            cx,
            Action::Export(Target::Mix),
        ))
        .child(gap(2.0))
        .child(icon(
            "undo",
            glyph::UNDO,
            None,
            "Undo   Ctrl+Z",
            app.can_undo(),
            cx,
            Action::Undo,
        ))
        .child(icon(
            "redo",
            glyph::REDO,
            None,
            "Redo   Ctrl+Y",
            app.can_redo(),
            cx,
            Action::Redo,
        ));
    let device = div()
        .id("title-device")
        .occlude()
        .flex()
        .flex_shrink(1.0)
        .min_w_0()
        .items_center()
        .gap(px(space::ITEM_X))
        .mx(px(kit::TITLE_INSET))
        .children(level(app))
        .child(microphone(app, cx).inspect_as("microphone"));
    kit::top_row("title-bar", &app.ui.title_bar)
        .pl(px(kit::leading_inset()))
        .child(kit::app_mark(glyph::MICROPHONE, APP_NAME, cx))
        .child(project)
        .child(actions)
        .child(div().flex_1().min_w_0())
        .child(device)
        .child(kit::window_controls(window, pal.canvas))
        .inspect_as("title bar")
        .into_any_element()
}

pub fn status(app: &App) -> AnyElement {
    let n = app.project.tracks.len();
    let tracks = if n == 1 {
        "1 track".to_string()
    } else {
        format!("{n} tracks")
    };
    let summary = format!("{tracks}, {}", theme::clock(app.project.end()));
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_between()
        .gap(px(16.0))
        .h(px(STATUS_ROW + 2.0 * STATUS_PAD_Y))
        .px(px(STATUS_PAD_X))
        .bg(theme::palette().panel)
        .border_t_1()
        .border_color(theme::palette().line)
        .text_color(theme::palette().text_dim)
        .whitespace_nowrap()
        .child(div().min_w_0().truncate().child(app.status.clone()))
        .child(div().flex_none().child(summary))
        .inspect_as("status bar")
        .into_any_element()
}
