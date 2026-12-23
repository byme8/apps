use std::ops::Range;

use gpui::{Context, ScrollHandle, SharedString, Window};

use super::command_picker;
use super::file_picker::Files;
use crate::server::event::AgentCommand;
use crate::thread::mention;
use crate::ui::pane::Pane;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub name: SharedString,
    pub detail: SharedString,
    pub written: SharedString,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Commands,
    Files,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Word {
    source: Source,
    range: Range<usize>,
    written: String,
    typed: String,
}

impl Word {
    fn at(text: &str, caret: usize) -> Option<Self> {
        let command = command_picker::at(text, caret).map(|range| {
            let typed = command_picker::typed(text, caret);
            (Source::Commands, range, typed)
        });
        let (source, range, typed) = command.or_else(|| {
            let range = mention::at(text, caret)?;
            let typed = mention::typed(text, &range, caret);
            Some((Source::Files, range, typed))
        })?;
        let written = text.get(range.clone())?.to_string();
        Some(Self {
            source,
            range,
            written,
            typed,
        })
    }

    fn is_same(&self, other: &Self) -> bool {
        self.range.start == other.range.start && self.written == other.written
    }

    fn goes_on(&self, old: &Self) -> bool {
        self.range.start == old.range.start && self.source == old.source
    }
}

#[derive(Default)]
pub struct Picker {
    seen: String,
    word: Option<Word>,
    closed: Option<Word>,
    pub(super) rows: Vec<Row>,
    pub(super) cursor: usize,
    pub(super) answered: bool,
    pub(super) scroll: ScrollHandle,
    pub(super) files: Files,
}

impl Picker {
    pub fn forget(&mut self, text: &str) {
        self.seen = text.to_string();
        self.word = None;
        self.closed = None;
    }

    fn follow(&mut self, text: &str, caret: usize) -> bool {
        let was_typed = self.seen != text;
        if was_typed {
            self.seen = text.to_string();
        }
        let found = Word::at(text, caret);
        let changed = found.as_ref().zip(self.closed.as_ref());
        if changed.is_some_and(|(word, closed)| !word.is_same(closed)) {
            self.closed = None;
        }
        let open = self.word.as_ref();
        let word = found
            .filter(|_| self.closed.is_none())
            .filter(|word| was_typed || open.is_some_and(|open| word.goes_on(open)));
        if word == self.word {
            return false;
        }
        let goes_on = word.as_ref().zip(open);
        if !goes_on.is_some_and(|(word, open)| word.goes_on(open)) {
            self.rows.clear();
        }
        self.word = word;
        self.answered = false;
        true
    }

    pub(super) fn source(&self) -> Option<Source> {
        self.word.as_ref().map(|word| word.source)
    }

    pub(super) fn path_typed(&self) -> Option<String> {
        let word = self.word.as_ref()?;
        (word.source == Source::Files).then(|| word.typed.clone())
    }

    pub(super) fn answer(&mut self, rows: Vec<Row>) {
        if self.answered && rows == self.rows {
            return;
        }
        let kept = self.rows.get(self.cursor).filter(|_| self.answered);
        let cursor = kept.and_then(|kept| rows.iter().position(|row| row == kept));
        self.cursor = cursor.unwrap_or(0);
        self.rows = rows;
        self.answered = true;
        self.scroll.scroll_to_item(self.cursor);
    }

    pub fn refresh_commands(&mut self, commands: &[AgentCommand]) {
        if let Some(word) = &self.word
            && word.source == Source::Commands
        {
            let rows = command_picker::rows(commands, &word.typed);
            self.answer(rows);
        }
    }

    pub(super) fn is_open(&self) -> bool {
        match self.source() {
            Some(Source::Commands) => !self.rows.is_empty(),
            Some(Source::Files) => true,
            None => false,
        }
    }

    fn takes_keys(&self) -> bool {
        self.is_open() && !(self.answered && self.rows.is_empty())
    }

    fn close(&mut self) {
        self.closed = self.word.take();
    }

    fn step(&mut self, by: isize) {
        let last = self.rows.len().saturating_sub(1);
        self.cursor = self.cursor.saturating_add_signed(by).min(last);
        self.scroll.scroll_to_item(self.cursor);
    }
}

impl Pane {
    pub(super) fn follow_caret(&mut self, cx: &mut Context<Self>) {
        let composer = &mut self.composer;
        let field = composer.field.read(cx);
        if composer.picker.seen != field.text() {
            composer.attachments.wait_to_send(false);
        }
        if !composer.picker.follow(field.text(), field.cursor()) {
            return;
        }
        match composer.picker.source() {
            Some(Source::Commands) => composer.picker.refresh_commands(self.thread.commands()),
            Some(Source::Files) => self.search_files(cx),
            None => {}
        }
        cx.notify();
    }

    pub(super) fn close_picker(&mut self, cx: &mut Context<Self>) {
        self.composer.picker.close();
        cx.notify();
    }

    pub(super) fn cancel_picker(&mut self, cx: &mut Context<Self>) {
        if self.composer.picker.is_open() {
            cx.stop_propagation();
            self.close_picker(cx);
        }
    }

    pub(super) fn step_picker(&mut self, by: isize, cx: &mut Context<Self>) {
        if self.composer.picker.takes_keys() {
            cx.stop_propagation();
            self.composer.picker.step(by);
            cx.notify();
        }
    }

    pub(super) fn pick_selected(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let picker = &self.composer.picker;
        if !picker.takes_keys() {
            return false;
        }
        cx.stop_propagation();
        let selected = picker.answered.then_some(picker.cursor);
        if let Some(at) = selected {
            self.take_row(at, window, cx);
        }
        true
    }

    pub(super) fn take_row(&mut self, at: usize, window: &mut Window, cx: &mut Context<Self>) {
        let picker = &mut self.composer.picker;
        let Some(row) = picker.rows.get(at).cloned() else {
            return;
        };
        let Some(Word { range, .. }) = picker.word.take() else {
            return;
        };
        self.composer.field.update(cx, |field, cx| {
            let rest = field.text().get(range.end..).unwrap_or_default();
            let end = range.end + usize::from(rest.starts_with(' '));
            field.replace(range.start..end, &format!("{} ", row.written), window, cx);
        });
        cx.notify();
    }
}
