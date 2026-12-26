use std::time::Instant;

use gpui::{
    Context, Entity, EventEmitter, Focusable, Subscription, Window, div, prelude::*, px, relative,
};
use ui_kit_gpui::dialog::fade_in;
use ui_kit_gpui::dialog_focus::DialogFocus;
use ui_kit_gpui::filter_list::{FilterItem, FilterList, FilterListEvent};

use super::new_thread::{WIDTH, centred};
use super::sidebar::OfferedParent;
use crate::thread::ThreadId;

pub enum ParentEvent {
    Picked(ThreadId),
    Cancelled,
}

pub struct ParentPicker {
    list: Entity<FilterList>,
    focus: DialogFocus,
    born: Instant,
    opened: Option<f64>,
    _events: Subscription,
}

impl EventEmitter<ParentEvent> for ParentPicker {}

fn item(offered: &OfferedParent) -> FilterItem {
    let OfferedParent { title, section, .. } = offered;
    FilterItem::new(title.clone())
        .detail(section.clone())
        .search(format!("{title} {section}"))
}

impl ParentPicker {
    pub fn new(offered: &[OfferedParent], window: &mut Window, cx: &mut Context<Self>) -> Self {
        let items = offered.iter().map(item).collect();
        let threads: Vec<ThreadId> = offered.iter().map(|offered| offered.id).collect();
        let list = cx.new(|cx| {
            FilterList::new("Move under…", cx)
                .with_width(WIDTH)
                .with_empty("No threads found")
                .with_items(items, cx)
        });
        let events = cx.subscribe_in(&list, window, move |picker, _, event, window, cx| {
            let event = match event {
                FilterListEvent::Chosen(at) => ParentEvent::Picked(threads[*at]),
                FilterListEvent::Dismissed => ParentEvent::Cancelled,
                FilterListEvent::Action(_) => return,
            };
            picker.finish(event, window, cx);
        });
        let mut focus = DialogFocus::new(cx);
        let field = list.read(cx).field().focus_handle(cx);
        focus.open(Some(&field), window, cx);
        Self {
            list,
            focus,
            born: Instant::now(),
            opened: None,
            _events: events,
        }
    }

    fn finish(&mut self, event: ParentEvent, window: &mut Window, cx: &mut Context<Self>) {
        self.focus.close(window, cx);
        cx.emit(event);
    }
}

impl Render for ParentPicker {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let now = self.born.elapsed().as_secs_f64();
        let alpha = fade_in(&mut self.opened, true, now, window);
        let panel = self.focus.scope(
            div().flex().flex_col().min_h_0().child(self.list.clone()),
            cx.listener(|picker, _, window, cx| {
                picker.finish(ParentEvent::Cancelled, window, cx);
            }),
        );
        div()
            .absolute()
            .top(px(0.0))
            .left(px(0.0))
            .size(relative(1.0))
            .child(centred("parent-picker", alpha, panel, window))
    }
}
