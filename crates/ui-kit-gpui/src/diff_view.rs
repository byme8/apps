use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::rc::Rc;

use gpui::{Context, UniformListScrollHandle};

use crate::diff_view_edit::EditState;
pub use crate::diff_view_edit::{DiffViewEvent, Pos};
use crate::diff_view_model::{self as model, Diff, Row, Shown};
use crate::diff_view_overview::{HScroll, Mark};
use crate::diff_view_select::SelectState;
pub use crate::diff_view_select::{Column, DIFF_CONTEXT, DiffSelection, TextPoint};
use crate::diff_view_wrap::Wrap;

pub use crate::diff_view_inline::{MAX_WORD_DIFF_CHARS, SpanColor, StyleSpan};
pub use crate::diff_view_model::{DiffMode, PreparedDiff, Side, prepare};
pub use crate::diff_view_overview::OVERVIEW_WIDTH;
pub use crate::diff_view_render::{MONO_PREFERENCE, mono_family};
pub use crate::diff_view_row::{DiffFills, ROW_HEIGHT as DIFF_ROW_HEIGHT};

pub const DEFAULT_CONTEXT: u32 = 3;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hit {
    pub row: u32,
    pub side: Side,
    pub line: u32,
    pub range: Range<usize>,
}

type Ranges = Vec<Range<usize>>;

pub struct DiffView {
    pub(crate) old: Vec<String>,
    pub(crate) new: Vec<String>,
    pub(crate) old_spans: Vec<Vec<StyleSpan>>,
    pub(crate) new_spans: Vec<Vec<StyleSpan>>,
    pub(crate) diff: Diff,
    pub(crate) mode: DiffMode,
    context: u32,
    collapse: bool,
    pub(crate) contents: bool,
    pub(crate) rows: Vec<Row>,
    pub(crate) expanded: HashSet<u32>,
    pub(crate) shown: Vec<Shown>,
    pub(crate) to_shown: Vec<u32>,
    pub(crate) changes: Vec<u32>,
    pub(crate) marks: Rc<Vec<Mark>>,
    pub(crate) hit_rows: Rc<Vec<u32>>,
    pub(crate) intra: HashMap<u32, (Ranges, Ranges)>,
    pub(crate) old_hits: HashMap<u32, Ranges>,
    pub(crate) new_hits: HashMap<u32, Ranges>,
    pub(crate) hits: Vec<Hit>,
    pub(crate) current_hit: Option<usize>,
    pub(crate) current_change: Option<usize>,
    pub(crate) scroll: UniformListScrollHandle,
    pub(crate) hscroll: HScroll,
    pub(crate) widest: usize,
    pub(crate) char_width: f32,
    pub(crate) text_width: f32,
    pub(crate) query: String,
    pub(crate) select: SelectState,
    pub(crate) wrap: Wrap,
    pub(crate) edit: EditState,
}

impl DiffView {
    pub fn new(cx: &mut Context<Self>) -> Self {
        DiffView {
            old: Vec::new(),
            new: Vec::new(),
            old_spans: Vec::new(),
            new_spans: Vec::new(),
            diff: Diff::default(),
            mode: DiffMode::SideBySide,
            context: DEFAULT_CONTEXT,
            collapse: true,
            contents: false,
            rows: Vec::new(),
            expanded: HashSet::new(),
            shown: Vec::new(),
            to_shown: Vec::new(),
            changes: Vec::new(),
            marks: Rc::default(),
            hit_rows: Rc::default(),
            intra: HashMap::new(),
            old_hits: HashMap::new(),
            new_hits: HashMap::new(),
            hits: Vec::new(),
            current_hit: None,
            current_change: None,
            scroll: UniformListScrollHandle::new(),
            hscroll: HScroll::default(),
            widest: 0,
            char_width: 0.0,
            text_width: 0.0,
            query: String::new(),
            select: SelectState::new(cx),
            wrap: Wrap::default(),
            edit: EditState::default(),
        }
    }

    pub fn set_texts(&mut self, old: &str, new: &str, cx: &mut Context<Self>) {
        self.set_prepared(prepare(old, new), cx);
    }

    pub fn set_lines(&mut self, old: Vec<String>, new: Vec<String>, cx: &mut Context<Self>) {
        self.set_prepared(PreparedDiff::from_lines(old, new), cx);
    }

    pub fn set_prepared(&mut self, prepared: PreparedDiff, cx: &mut Context<Self>) {
        let PreparedDiff {
            old,
            new,
            diff,
            widest,
        } = prepared;
        (self.old, self.new, self.diff, self.widest) = (old, new, diff, widest);
        self.old_spans.clear();
        self.new_spans.clear();
        self.intra.clear();
        self.old_hits.clear();
        self.new_hits.clear();
        self.expanded.clear();
        self.edit.reset();
        self.rebuild();
        let query = std::mem::take(&mut self.query);
        self.set_query(&query, cx);
    }

    pub fn set_spans(&mut self, side: Side, spans: Vec<Vec<StyleSpan>>, cx: &mut Context<Self>) {
        match side {
            Side::Old => self.old_spans = spans,
            Side::New => self.new_spans = spans,
        }
        cx.notify();
    }

    pub fn mode(&self) -> DiffMode {
        self.mode
    }

    pub fn auto_unified(&self) -> bool {
        self.mode == DiffMode::SideBySide && model::is_pure(&self.diff)
    }

    pub(crate) fn layout(&self) -> DiffMode {
        if self.auto_unified() {
            DiffMode::Unified
        } else {
            self.mode
        }
    }

    pub fn set_mode(&mut self, mode: DiffMode, cx: &mut Context<Self>) {
        if mode != self.mode {
            self.mode = mode;
            self.expanded.clear();
            self.rebuild();
            cx.notify();
        }
    }

    pub fn set_contents(&mut self, contents: bool, cx: &mut Context<Self>) {
        self.contents = contents;
        cx.notify();
    }

    pub(crate) fn unified_gutters(&self) -> f32 {
        if self.contents { 1.0 } else { 2.0 }
    }

    pub fn set_collapse(&mut self, collapse: bool, cx: &mut Context<Self>) {
        self.collapse = collapse;
        self.expanded.clear();
        self.refresh_shown();
        cx.notify();
    }

    pub fn set_context(&mut self, lines: u32, cx: &mut Context<Self>) {
        self.context = lines;
        self.expanded.clear();
        self.refresh_shown();
        cx.notify();
    }

    pub fn counts(&self) -> (u32, u32) {
        self.diff.counts()
    }

    pub fn change_count(&self) -> usize {
        self.changes.len()
    }

    pub fn set_query(&mut self, query: &str, cx: &mut Context<Self>) -> usize {
        self.query = query.to_owned();
        let group = |hits: Vec<(u32, Range<usize>)>| {
            let mut map: HashMap<u32, Ranges> = HashMap::new();
            for (line, range) in hits {
                map.entry(line).or_default().push(range);
            }
            map
        };
        self.old_hits = group(model::find(&self.old, query));
        self.new_hits = group(model::find(&self.new, query));
        self.current_hit = None;
        self.order_hits();
        cx.notify();
        self.hits.len()
    }

    pub fn match_count(&self) -> usize {
        self.hits.len()
    }

    pub fn current_match(&self) -> Option<usize> {
        self.current_hit
    }

    pub fn current_hit(&self) -> Option<&Hit> {
        self.current_hit.map(|i| &self.hits[i])
    }

    pub(crate) fn expand(&mut self, start: u32, cx: &mut Context<Self>) {
        self.expanded.insert(start);
        self.refresh_shown();
        cx.notify();
    }

    fn rebuild(&mut self) {
        self.rows = self.diff.rows(self.layout());
        self.refresh_new_rows();
        self.select.selection = None;
        self.hits.clear();
        self.current_hit = None;
        self.refresh_shown();
        self.order_hits();
    }

    pub(crate) fn refresh_shown(&mut self) {
        self.shown = model::shown(&self.rows, self.context, self.collapse, &self.expanded);
        self.to_shown = model::row_to_shown(self.rows.len(), &self.shown);
        self.changes = model::change_starts(&self.rows, &self.shown);
        self.current_change = None;
        self.refresh_display();
        let marks = self.changes.iter().map(|&start| {
            let mut m = Mark {
                at: start,
                len: 0,
                removed: false,
                added: false,
            };
            for s in &self.shown[start as usize..] {
                let Shown::Row(r) = *s else { break };
                let row = self.rows[r as usize];
                if !row.changed {
                    break;
                }
                m.len += 1;
                m.removed |= row.old.is_some();
                m.added |= row.new.is_some();
            }
            m
        });
        self.marks = Rc::new(marks.collect());
        self.hit_rows = Rc::new(
            self.hits
                .iter()
                .map(|h| self.to_shown[h.row as usize])
                .collect(),
        );
    }

    fn order_hits(&mut self) {
        let mut hits = Vec::new();
        for (i, row) in self.rows.iter().enumerate() {
            let mut take = |side: Side, line: Option<u32>, map: &HashMap<u32, Ranges>| {
                let Some(line) = line else { return };
                for range in map.get(&line).into_iter().flatten() {
                    hits.push(Hit {
                        row: i as u32,
                        side,
                        line,
                        range: range.clone(),
                    });
                }
            };
            if row.changed {
                take(Side::Old, row.old, &self.old_hits);
            }
            take(Side::New, row.new, &self.new_hits);
        }
        self.hits = hits;
        self.hit_rows = Rc::new(
            self.hits
                .iter()
                .map(|h| self.to_shown[h.row as usize])
                .collect(),
        );
    }
}
