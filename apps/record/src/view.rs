use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{
    BackgroundExecutor, Bounds, Context, DismissEvent, Entity, FocusHandle, Focusable, Pixels,
    Point, ScrollHandle, Subscription, Window, div, prelude::*, px,
};
use ui_kit_gpui::chrome::{TitleBarState, window_edges};
use ui_kit_gpui::dialog_focus::DialogFocus;
use ui_kit_gpui::focus::focus_home;
use ui_kit_gpui::frame;
use ui_kit_gpui::inspect::{self, InspectExt};
use ui_kit_gpui::menu::{ContextMenu, MenuItem};
use ui_kit_gpui::number_field::NumberField;
use ui_kit_gpui::text_field::{TextField, TextFieldEvent};

use crate::app::App;
use crate::theme::{self, text};
use crate::ui_filter_fields::Cards;
use crate::ui_gesture::Gesture;

const BUSY_POLL: Duration = Duration::from_millis(30);
const IDLE_POLL: Duration = Duration::from_millis(1000);
const SIDE_WIDTH: f32 = 300.0;
const SIDE_PAD: f32 = 18.0;

pub struct ModFields {
    pub track: u64,
    pub count: usize,
    pub offset: Entity<NumberField>,
    pub ranges: Vec<(Entity<NumberField>, Entity<NumberField>)>,
    pub _subscriptions: Vec<Subscription>,
}

pub struct Ui {
    pub focus: FocusHandle,
    pub title_bar: TitleBarState,
    _frame: Subscription,
    executor: BackgroundExecutor,
    clock: Instant,
    pub name: Option<Entity<TextField>>,
    name_subscription: Option<Subscription>,
    pub dialog_opened: Option<f64>,
    pub dialog_focus: DialogFocus,
    menu: Option<Entity<ContextMenu>>,
    menu_subscription: Option<Subscription>,
    pub fields: Option<ModFields>,
    pub cards: Cards,
    pub area: Rc<Cell<Bounds<Pixels>>>,
    pub scroll_y: f32,
    pub gesture: Option<Gesture>,
    pub log_scroll: ScrollHandle,
    pub log_len: usize,
}

impl Ui {
    pub fn new(window: &mut Window, cx: &mut Context<App>) -> Self {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        Self {
            focus,
            title_bar: TitleBarState::default(),
            _frame: frame::follow(window, cx),
            executor: cx.background_executor().clone(),
            clock: cx.background_executor().now(),
            name: None,
            name_subscription: None,
            dialog_opened: None,
            dialog_focus: DialogFocus::new(cx),
            menu: None,
            menu_subscription: None,
            fields: None,
            cards: Cards::default(),
            area: Rc::new(Cell::new(Bounds::default())),
            scroll_y: 0.0,
            gesture: None,
            log_scroll: ScrollHandle::new(),
            log_len: 0,
        }
    }

    pub fn now(&self) -> f64 {
        crate::fixture::clock().unwrap_or_else(|| (self.executor.now() - self.clock).as_secs_f64())
    }

    pub fn name_field(
        &mut self,
        name: String,
        label: &str,
        window: &mut Window,
        cx: &mut Context<App>,
    ) {
        let field = cx.new(|cx| {
            TextField::new(cx)
                .with_text(name)
                .with_label(label.to_owned())
        });
        field.update(cx, |f, cx| f.select_all(cx));
        let target = field.focus_handle(cx);
        self.dialog_focus.open(Some(&target), window, cx);
        self.name_subscription =
            Some(
                cx.subscribe_in(&field, window, |app, _, e: &TextFieldEvent, window, cx| {
                    match e {
                        TextFieldEvent::Submit => app.confirm_dialog(window, cx),
                        TextFieldEvent::Cancel => app.cancel_dialog(window, cx),
                        TextFieldEvent::Changed => {}
                    }
                    cx.notify();
                }),
            );
        self.name = Some(field);
    }

    pub fn drop_name_field(&mut self) {
        self.name = None;
        self.name_subscription = None;
    }
}

impl App {
    pub fn start(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let this = cx.weak_entity();
        window.on_window_should_close(cx, move |_, cx| {
            this.update(cx, |app, cx| {
                let close = app.should_close();
                cx.notify();
                close
            })
            .unwrap_or(true)
        });
        cx.spawn_in(window, async move |this, cx| {
            let mut wait = Duration::ZERO;
            loop {
                cx.background_executor().timer(wait).await;
                let busy = this.update_in(cx, |app, window, cx| {
                    let now = app.ui.now();
                    app.poll(now, window);
                    cx.notify();
                    app.busy()
                });
                match busy {
                    Ok(busy) => wait = if busy { BUSY_POLL } else { IDLE_POLL },
                    Err(_) => break,
                }
            }
        })
        .detach();
    }

    pub fn open_menu(
        &mut self,
        at: Point<Pixels>,
        items: Vec<MenuItem>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let menu = cx.new(|cx| ContextMenu::new(at, items, window, cx));
        self.ui.menu_subscription = Some(cx.subscribe(&menu, |app, _, _: &DismissEvent, cx| {
            app.ui.menu = None;
            app.ui.menu_subscription = None;
            cx.notify();
        }));
        self.ui.menu = Some(menu);
    }
}

impl Render for App {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        inspect::begin_frame(false, cx);
        let now = self.ui.now();
        self.advance_phase(now);
        if self.phase.moving {
            window.request_animation_frame();
        }
        if window.focused(cx).is_none() {
            let focus = self.ui.focus.clone();
            cx.defer_in(window, move |_, window, cx| window.focus(&focus, cx));
        }
        let live = self.recording.is_some() && self.phase.lanes <= 0.0;
        let side = if live {
            let panel = crate::ui_record::side(self, cx).opacity(self.phase.live);
            panel.inspect_as("recording panel")
        } else {
            let panel = crate::ui_mods::panel(self, window, cx).opacity(self.phase.lanes);
            panel.inspect_as("modifications")
        };
        let stage = if live {
            crate::ui_record::live(self)
        } else {
            div()
                .size_full()
                .opacity(self.phase.lanes)
                .child(crate::ui_wave::view(self, window, cx))
                .into_any_element()
        };
        let body = div()
            .flex()
            .flex_1()
            .min_h_0()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .child(crate::ui_tools::row(self, cx))
                    .child(
                        div()
                            .relative()
                            .flex_1()
                            .min_h_0()
                            .child(stage)
                            .inspect_as("track view"),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_none()
                    .w(px(SIDE_WIDTH))
                    .p(px(SIDE_PAD))
                    .bg(theme::palette().sidebar)
                    .border_l_1()
                    .border_color(theme::palette().line)
                    .overflow_hidden()
                    .child(side)
                    .inspect_as("side panel"),
            );
        let root = focus_home(div(), &self.ui.focus)
            .key_context(crate::keys::KEY_CONTEXT)
            .track_focus(&self.ui.focus)
            .relative()
            .flex()
            .flex_col()
            .size_full()
            .bg(theme::palette().canvas)
            .font_family(theme::body_font(cx))
            .text_size(px(text::BODY))
            .text_color(theme::palette().text);
        crate::keys::listen(root, cx)
            .child(crate::ui_bar::title(self, window, cx))
            .child(body)
            .child(crate::ui_bar::status(self))
            .children(crate::ui_dialogs::render(self, now, window, cx))
            .children(self.ui.menu.clone())
            .child(window_edges(window))
            .children(crate::ui_gesture::tracker(self, cx))
            .child(ui_kit_gpui::snapshot::probe())
            .inspect_as("window")
    }
}
