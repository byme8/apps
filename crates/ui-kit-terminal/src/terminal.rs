use std::borrow::Cow;
use std::io;

use alacritty_terminal::event::Event;
use alacritty_terminal::event_loop::{EventLoopSender, Msg};
use alacritty_terminal::grid::Scroll;
use alacritty_terminal::term::TermMode;
use futures::StreamExt;
use gpui::{
    App, AppContext, Bounds, ClipboardItem, Context, Entity, EventEmitter, FocusHandle, Focusable,
    Pixels, Point, SharedString, Task,
};

use crate::colors;
use crate::pty::{self, SharedTerm, Size, TerminalOptions};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TerminalEvent {
    TitleChanged,
    Bell,
    Exited,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Layout {
    pub origin: Point<Pixels>,
    pub cell_width: Pixels,
    pub cell_height: Pixels,
    pub cols: usize,
    pub rows: usize,
}

pub struct Terminal {
    pub(crate) term: SharedTerm,
    sender: EventLoopSender,
    pub(crate) focus: FocusHandle,
    size: Size,
    pub(crate) layout: Option<Layout>,
    pub(crate) cursor_bounds: Option<Bounds<Pixels>>,
    pub(crate) marked: Option<String>,
    pub(crate) selecting: bool,
    pub(crate) scroll_rest: Pixels,
    title: Option<SharedString>,
    exited: bool,
    _events: Task<()>,
}

impl EventEmitter<TerminalEvent> for Terminal {}

impl Focusable for Terminal {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Terminal {
    pub fn spawn(options: &TerminalOptions, cx: &mut App) -> io::Result<Entity<Terminal>> {
        let spawned = pty::spawn(options, Size::INITIAL)?;
        Ok(cx.new(|cx| Terminal::new(spawned, cx)))
    }

    fn new(spawned: pty::Spawned, cx: &mut Context<Self>) -> Self {
        let pty::Spawned {
            term,
            sender,
            mut events,
        } = spawned;
        let pump = cx.spawn(async move |this, cx| {
            while let Some(event) = events.next().await {
                if this
                    .update(cx, |this, cx| this.on_event(event, cx))
                    .is_err()
                {
                    break;
                }
            }
        });
        Terminal {
            term,
            sender,
            focus: cx.focus_handle(),
            size: Size::INITIAL,
            layout: None,
            cursor_bounds: None,
            marked: None,
            selecting: false,
            scroll_rest: Pixels::ZERO,
            title: None,
            exited: false,
            _events: pump,
        }
    }

    pub fn title(&self) -> Option<SharedString> {
        self.title.clone()
    }

    pub fn exited(&self) -> bool {
        self.exited
    }

    pub fn send_text(&mut self, text: &str, cx: &mut Context<Self>) {
        self.input(text.as_bytes().to_vec(), cx);
    }

    pub(crate) fn mode(&self) -> TermMode {
        *self.term.lock().mode()
    }

    fn write(&self, bytes: impl Into<Cow<'static, [u8]>>) {
        let _ = self.sender.send(Msg::Input(bytes.into()));
    }

    pub(crate) fn input(&mut self, bytes: Vec<u8>, cx: &mut Context<Self>) {
        if bytes.is_empty() {
            return;
        }
        {
            let mut term = self.term.lock();
            term.selection = None;
            term.scroll_display(Scroll::Bottom);
        }
        self.write(bytes);
        cx.notify();
    }

    pub(crate) fn resize(&mut self, size: Size) {
        if self.size == size {
            return;
        }
        self.size = size;
        self.term.lock().resize(size);
        let _ = self.sender.send(Msg::Resize(size.window()));
    }

    pub(crate) fn copy(&mut self, cx: &mut Context<Self>) -> bool {
        let text = {
            let mut term = self.term.lock();
            let text = term.selection_to_string().filter(|t| !t.is_empty());
            if text.is_some() {
                term.selection = None;
            }
            text
        };
        let Some(text) = text else { return false };
        cx.write_to_clipboard(ClipboardItem::new_string(text));
        cx.notify();
        true
    }

    pub(crate) fn paste(&mut self, cx: &mut Context<Self>) {
        let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) else {
            return;
        };
        let bytes = if self.mode().contains(TermMode::BRACKETED_PASTE) {
            format!("\x1b[200~{}\x1b[201~", text.replace('\x1b', ""))
        } else {
            text.replace("\r\n", "\r").replace('\n', "\r")
        };
        self.input(bytes.into_bytes(), cx);
    }

    fn on_event(&mut self, event: Event, cx: &mut Context<Self>) {
        match event {
            Event::Wakeup | Event::MouseCursorDirty | Event::CursorBlinkingChange => cx.notify(),
            Event::Title(title) => self.set_title(Some(title.into()), cx),
            Event::ResetTitle => self.set_title(None, cx),
            Event::PtyWrite(text) => self.write(text.into_bytes()),
            Event::ClipboardStore(_, text) => {
                cx.write_to_clipboard(ClipboardItem::new_string(text))
            }
            Event::ClipboardLoad(_, format) => {
                let text = cx
                    .read_from_clipboard()
                    .and_then(|item| item.text())
                    .unwrap_or_default();
                self.write(format(&text).into_bytes());
            }
            Event::ColorRequest(index, format) => {
                let rgb = colors::report(index, self.term.lock().colors());
                self.write(format(rgb).into_bytes());
            }
            Event::TextAreaSizeRequest(format) => {
                self.write(format(self.size.window()).into_bytes())
            }
            Event::Bell => cx.emit(TerminalEvent::Bell),
            Event::Exit | Event::ChildExit(_) => {
                if !self.exited {
                    self.exited = true;
                    cx.emit(TerminalEvent::Exited);
                    cx.notify();
                }
            }
        }
    }

    fn set_title(&mut self, title: Option<SharedString>, cx: &mut Context<Self>) {
        if self.title != title {
            self.title = title;
            cx.emit(TerminalEvent::TitleChanged);
        }
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        let _ = self.sender.send(Msg::Shutdown);
    }
}
