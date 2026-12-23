use gpui::{Context, DismissEvent, Pixels, Point, Window, point, prelude::*, px};
use ui_kit_gpui::menu::{ContextMenu, MenuItem};

use super::Tabs;
use super::view::{TabBar, TabsEvent};
use crate::thread::ThreadId;

type Run = Box<dyn Fn(&mut TabBar, &mut Context<TabBar>)>;

fn change(run: impl Fn(&mut Tabs) + 'static) -> Run {
    Box::new(move |bar, cx| bar.change(cx, &run))
}

fn close(threads: Vec<ThreadId>) -> Run {
    Box::new(move |_, cx| cx.emit(TabsEvent::Close(threads.clone())))
}

fn shift(thread: ThreadId, by: isize) -> Run {
    change(move |tabs| {
        if let Some(from) = tabs.find(thread) {
            tabs.move_tab(from, from.saturating_add_signed(by));
        }
    })
}

impl TabBar {
    pub(super) fn open_active_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(at) = self.tabs().active else {
            return;
        };
        let scroll = &self.tabs().scroll;
        if let Some(tab) = scroll.bounds_for_item(at) {
            let below = tab.origin + scroll.offset() + point(px(0.0), tab.size.height);
            self.open_menu(at, below, window, cx);
        }
    }

    pub(super) fn open_menu(
        &mut self,
        at: usize,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(tab) = self.tabs().list.get(at) else {
            return;
        };
        let (thread, pinned, preview) = (tab.thread, tab.pinned, tab.preview);
        let tabs = self.tabs();
        let (others, right, all) = (tabs.others(thread), tabs.right_of(thread), tabs.all());
        let (goes_left, goes_right) = (tabs.can_move(thread, -1), tabs.can_move(thread, 1));
        let bar = cx.weak_entity();
        let item = |label: &'static str, enabled: bool, run: Run| {
            let bar = bar.clone();
            MenuItem::action(label, enabled, move |_, cx| {
                let _ = bar.update(cx, |bar, cx| run(bar, cx));
            })
        };
        let pin = if pinned { "Unpin" } else { "Pin" };
        let items = vec![
            item("Keep Open", preview, change(move |tabs| tabs.keep(thread))),
            item(
                pin,
                true,
                change(move |tabs| tabs.set_pinned(thread, !pinned)),
            ),
            item("Move Left", goes_left, shift(thread, -1)),
            item("Move Right", goes_right, shift(thread, 1)),
            MenuItem::separator(),
            item("Close", true, close(vec![thread])),
            item("Close Others", !others.is_empty(), close(others)),
            item("Close to the Right", !right.is_empty(), close(right)),
            item("Close All", !all.is_empty(), close(all)),
        ];
        let menu = cx.new(|cx| ContextMenu::new(position, items, window, cx));
        let closed = cx.subscribe(&menu, |bar, _, _: &DismissEvent, cx| {
            bar.menu = None;
            cx.notify();
        });
        self.menu = Some((menu, closed));
        cx.notify();
    }
}
