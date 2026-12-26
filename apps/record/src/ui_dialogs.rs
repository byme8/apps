use gpui::{
    AnyElement, ClickEvent, Context, Div, FocusHandle, SharedString, Window, div, prelude::*, px,
};
use ui_kit_gpui::dialog::{
    self as kit, SelectRadio, backdrop, checkbox, confirm_panel, on_select, radio, radio_group,
};
use ui_kit_gpui::dialog_focus::{DialogAccept, DialogCancel};
use ui_kit_gpui::glyph;
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::theme::space;
use ui_kit_gpui::widgets::{button, primary_button, tip};

use crate::app::{Action, App, Dialog, Target};
use crate::encode::Format;
use crate::theme::{self, text};
use crate::ui_bar::icon;
use crate::ui_flow_dialogs::{OVERWRITE, opacity, overwrite_body, overwrite_title};
use crate::ui_mic::mic_state;

const WIDTH: f32 = 420.0;
const MICS_WIDTH: f32 = 460.0;
const MIC_NAME: f32 = 330.0;

impl App {
    pub fn close_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.dialog = None;
        self.ui.drop_name_field();
        if !self.ui.dialog_focus.close(window, cx) {
            window.focus(&self.ui.focus, cx);
        }
    }

    pub fn cancel_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.selection = None;
        self.close_dialog(window, cx);
    }

    pub fn confirm_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let typed = self
            .ui
            .name
            .as_ref()
            .map(|f| f.read(cx).text().trim().to_string())
            .unwrap_or_default();
        let action = match &self.dialog {
            Some(Dialog::Rename(id)) => Action::RenameTrack(*id, typed),
            Some(Dialog::NewGroup) => Action::AddGroup(typed),
            Some(Dialog::Export(target, format)) => Action::ExportAs(*target, *format),
            Some(Dialog::Discard(next)) => Action::Go(*next),
            Some(Dialog::OverwriteFlow(id, _)) => Action::OverwriteFlow(*id),
            Some(Dialog::Mics) | None => return self.close_dialog(window, cx),
        };
        self.close_dialog(window, cx);
        self.apply(action, window, cx);
    }
}

fn title(dialog: &Dialog) -> SharedString {
    match dialog {
        Dialog::Rename(..) => "Rename track".into(),
        Dialog::NewGroup => "New group".into(),
        Dialog::Export(Target::Mix, _) => "Export the mix".into(),
        Dialog::Export(Target::Track(_), _) => "Export track".into(),
        Dialog::Discard(_) => "Discard unsaved changes?".into(),
        Dialog::Mics => "Microphones".into(),
        Dialog::OverwriteFlow(_, file) => overwrite_title(file).into(),
    }
}

fn confirm_label(dialog: &Dialog) -> Option<&'static str> {
    match dialog {
        Dialog::Rename(..) => Some("Rename"),
        Dialog::NewGroup => Some("Add group"),
        Dialog::Export(..) => Some("Choose file..."),
        Dialog::Discard(_) => Some("Discard changes"),
        Dialog::OverwriteFlow(..) => Some(OVERWRITE),
        Dialog::Mics => None,
    }
}

pub fn render(
    app: &mut App,
    now: f64,
    window: &mut Window,
    cx: &mut Context<App>,
) -> Option<AnyElement> {
    let alpha = opacity(app, now, window);
    let dialog = app.dialog.as_ref()?;
    if !app.ui.dialog_focus.is_open() {
        cx.defer_in(window, |app, window, cx| {
            app.ui.dialog_focus.open(None, window, cx)
        });
    }
    let initial = app.ui.dialog_focus.initial().clone();
    let width = if matches!(dialog, Dialog::Mics) {
        MICS_WIDTH
    } else {
        WIDTH
    };
    let body = match dialog {
        Dialog::Rename(..) | Dialog::NewGroup => div().children(app.ui.name.clone()),
        Dialog::Export(target, format) => export(*target, *format, cx),
        Dialog::Discard(_) => {
            theme::dim("Edits since the last save will be lost. Recorded files stay on disk.")
        }
        Dialog::Mics => mics(app, &initial, cx),
        Dialog::OverwriteFlow(..) => overwrite_body(),
    };
    let cancel_first = matches!(dialog, Dialog::Discard(_) | Dialog::OverwriteFlow(..));
    let confirm_first = matches!(dialog, Dialog::Export(..));
    let buttons = match confirm_label(dialog) {
        Some(label) => kit::actions()
            .child(
                button("dialog-cancel", "Cancel", true)
                    .when(cancel_first, |b| b.track_focus(&initial))
                    .on_click(close(cx)),
            )
            .child(
                primary_button("dialog-confirm", label, theme::palette().accent, true)
                    .when(confirm_first, |b| b.track_focus(&initial))
                    .on_click(cx.listener(|app, _: &ClickEvent, window, cx| {
                        app.confirm_dialog(window, cx);
                        cx.notify();
                    })),
            ),
        None => kit::actions().child(
            button("dialog-close", "Close", true)
                .when(app.settings.priority.is_empty(), |b| {
                    b.track_focus(&initial)
                })
                .on_click(close(cx)),
        ),
    };
    let panel = confirm_panel("dialog", title(dialog))
        .w(px(width + 2.0 * space::DIALOG_PAD))
        .child(div().mt(px(8.0)).child(body))
        .child(buttons);
    let shade =
        backdrop("dialog-backdrop", alpha, panel.inspect_as("dialog").layer()).on_click(close(cx));
    let cancel = cx.listener(|app, _: &DialogCancel, window, cx| {
        app.cancel_dialog(window, cx);
        cx.notify();
    });
    let shade = if cancel_first {
        app.ui.dialog_focus.scope(shade, cancel)
    } else {
        let accept = cx.listener(|app, _: &DialogAccept, window, cx| {
            app.confirm_dialog(window, cx);
            cx.notify();
        });
        app.ui
            .dialog_focus
            .scope_with_default(shade, accept, cancel)
    };
    Some(shade.inspect_as("dialog backdrop").into_any_element())
}

fn close(cx: &mut Context<App>) -> impl Fn(&ClickEvent, &mut Window, &mut gpui::App) + 'static {
    cx.listener(|app, _: &ClickEvent, window, cx| {
        app.close_dialog(window, cx);
        cx.notify();
    })
}

fn export(target: Target, format: Format, cx: &mut Context<App>) -> Div {
    let note = match target {
        Target::Mix => {
            "Audible tracks are mixed at their positions with their cuts and filters applied. Sources stay untouched."
        }
        Target::Track(_) => {
            "The track's cuts and filters are applied. The source file stays untouched."
        }
    };
    let mut formats = radio_group("export-format", "Format")
        .mt(px(8.0))
        .flex()
        .flex_col()
        .gap(px(2.0));
    for f in Format::ALL {
        let choice = radio(format!("format-{}", f.extension()), f.label(), f == format);
        formats = formats.child(on_select(
            choice,
            cx.listener(move |app, _: &SelectRadio, _, cx| {
                if let Some(Dialog::Export(_, chosen)) = &mut app.dialog {
                    *chosen = f;
                }
                cx.notify();
            }),
        ));
    }
    div().child(theme::dim(note)).child(formats)
}

fn mics(app: &App, initial: &FocusHandle, cx: &mut Context<App>) -> Div {
    let note = "Recording uses the first connected microphone in this order and moves down the list if it disconnects.";
    let mut list = div()
        .flex()
        .flex_col()
        .gap(px(space::ITEM_Y))
        .child(theme::dim(note).mb(px(4.0)));
    let count = app.settings.priority.len();
    if count == 0 {
        list = list.child(theme::dim("No microphones found yet."));
    }
    for (i, mic) in app.settings.priority.iter().enumerate() {
        let (color, state) = mic_state(app, mic);
        let toggle = checkbox(format!("mic-use-{i}"), "", mic.enabled)
            .when(i == 0, |c| c.track_focus(initial))
            .aria_label(format!("Use {}", mic.name))
            .hoverable_tooltip(tip("Use this microphone"))
            .on_click(cx.listener(move |app, _: &ClickEvent, window, cx| {
                app.apply(Action::ToggleMic(i), window, cx);
                cx.notify();
            }));
        let name = div()
            .flex()
            .flex_col()
            .w(px(MIC_NAME))
            .min_w_0()
            .child(
                div()
                    .truncate()
                    .text_color(color)
                    .child(format!("{}. {}", i + 1, mic.name)),
            )
            .child(theme::label(state, text::SMALL, theme::palette().text_dim));
        list = list.child(
            div()
                .flex()
                .items_center()
                .gap(px(space::ITEM_X))
                .child(toggle)
                .child(name)
                .child(icon(
                    ("mic-up", i),
                    glyph::CARET_UP,
                    None,
                    "Higher priority",
                    i > 0,
                    cx,
                    Action::MoveMic(i, -1),
                ))
                .child(icon(
                    ("mic-down", i),
                    glyph::CARET_DOWN,
                    None,
                    "Lower priority",
                    i + 1 < count,
                    cx,
                    Action::MoveMic(i, 1),
                )),
        );
    }
    list
}
