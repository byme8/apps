use std::ops::Range;

use gpui::{
    AnyView, App, ClipboardItem, Context, CursorStyle, FocusHandle, HighlightStyle, KeyBinding,
    MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, Render, SharedString,
    StyledText, TextLayout, Window, actions, prelude::*, px,
};

use crate::text_field_word::word_at;
use crate::theme::{self, palette};
use crate::widgets::tip_surface;

actions!(ui_kit_tip, [CopyTip, SelectAllTip]);

pub const TIP_CONTEXT: &str = "KitTip";
pub const TIP_MAX_WIDTH: f32 = 360.0;

// BUG: `secondary-` panics in `KeyBinding::new` at the pinned gpui rev, so the modifier is chosen explicitly.
pub fn bind_keys(cx: &mut App) {
    let (copy, all) = if cfg!(target_os = "macos") {
        ("cmd-c", "cmd-a")
    } else {
        ("ctrl-c", "ctrl-a")
    };
    cx.bind_keys([
        KeyBinding::new(copy, CopyTip, Some(TIP_CONTEXT)),
        KeyBinding::new(all, SelectAllTip, Some(TIP_CONTEXT)),
    ]);
}

pub struct Tip {
    text: SharedString,
    selection: Range<usize>,
    anchor: usize,
    dragging: bool,
    layout: TextLayout,
    focus: FocusHandle,
    before: Option<FocusHandle>,
}

impl Tip {
    pub fn new(text: impl Into<SharedString>, cx: &mut Context<Self>) -> Self {
        Self {
            text: text.into(),
            selection: 0..0,
            anchor: 0,
            dragging: false,
            layout: TextLayout::default(),
            focus: cx.focus_handle(),
            before: None,
        }
    }

    pub fn selected_text(&self) -> &str {
        &self.text[self.selection.clone()]
    }

    fn index(&self, position: Point<Pixels>) -> usize {
        let at = self
            .layout
            .index_for_position(position)
            .unwrap_or_else(|at| at);
        let mut at = at.min(self.text.len());
        while !self.text.is_char_boundary(at) {
            at -= 1;
        }
        at
    }

    fn extend_to(&mut self, at: usize) {
        self.selection = self.anchor.min(at)..self.anchor.max(at);
    }

    fn down(&mut self, e: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if !self.focus.is_focused(window) {
            self.before = window.focused(cx);
            window.focus(&self.focus, cx);
        }
        let at = self.index(e.position);
        match e.click_count {
            2 => {
                self.selection = word_at(&self.text, at);
                self.anchor = self.selection.start;
            }
            n if n >= 3 => self.select_all(&SelectAllTip, window, cx),
            _ if e.modifiers.shift => self.extend_to(at),
            _ => {
                self.anchor = at;
                self.selection = at..at;
            }
        }
        self.dragging = e.click_count == 1;
        cx.notify();
    }

    fn moved(&mut self, e: &MouseMoveEvent, _: &mut Window, cx: &mut Context<Self>) {
        if self.dragging {
            let at = self.index(e.position);
            self.extend_to(at);
            cx.notify();
        }
    }

    fn up(&mut self, _: &MouseUpEvent, _: &mut Window, _: &mut Context<Self>) {
        self.dragging = false;
    }

    fn copy(&mut self, _: &CopyTip, _: &mut Window, cx: &mut Context<Self>) {
        if !self.selection.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(self.selected_text().to_owned()));
        }
    }

    fn select_all(&mut self, _: &SelectAllTip, _: &mut Window, cx: &mut Context<Self>) {
        self.anchor = 0;
        self.selection = 0..self.text.len();
        cx.notify();
    }

    fn hovered(&mut self, hovered: &bool, window: &mut Window, cx: &mut Context<Self>) {
        if !*hovered && self.focus.is_focused(window) {
            match self.before.take() {
                Some(before) => window.focus(&before, cx),
                None => window.blur(cx),
            }
        }
    }
}

impl Render for Tip {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mark = HighlightStyle {
            background_color: Some(palette().select.into()),
            ..Default::default()
        };
        let range = self.selection.clone();
        let styled = StyledText::new(self.text.clone())
            .with_highlights((!range.is_empty()).then_some((range, mark)));
        self.layout = styled.layout().clone();
        tip_surface()
            .id("kit-tip")
            .font_family(theme::fonts(cx).body.clone())
            .whitespace_normal()
            .max_w(px(TIP_MAX_WIDTH))
            .key_context(TIP_CONTEXT)
            .track_focus(&self.focus)
            .cursor(CursorStyle::IBeam)
            .on_action(cx.listener(Self::copy))
            .on_action(cx.listener(Self::select_all))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::down))
            .on_mouse_move(cx.listener(Self::moved))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::up))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::up))
            .on_hover(cx.listener(Self::hovered))
            .child(styled)
    }
}

pub fn tip(text: impl Into<SharedString>) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let text = text.into();
    move |_, cx| {
        let text = text.clone();
        cx.new(|cx| Tip::new(text, cx)).into()
    }
}
