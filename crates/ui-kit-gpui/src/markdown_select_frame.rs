use std::cell::RefCell;
use std::ops::Range;
use std::rc::Rc;
use std::vec::IntoIter;

use gpui::{
    AnyElement, Bounds, CursorStyle, HitboxBehavior, Hsla, Pixels, Point, SharedString, StyledText,
    TextAlign, TextLayout, TextRun, canvas, div, prelude::*, px,
};

use crate::markdown_code::{Spans, styled_code};
use crate::markdown_copy::Copying;
use crate::markdown_select_flat::Flat;
use crate::markdown_select_rows::{rects, rows};
use crate::markdown_view_code::code_backing;
use crate::theme::palette;

pub(crate) struct Link {
    pub(crate) range: Range<usize>,
    pub(crate) url: SharedString,
}

struct Drawn {
    layout: TextLayout,
    align: TextAlign,
    run: Range<usize>,
    clip: Bounds<Pixels>,
    links: Rc<[Link]>,
}

#[derive(Default)]
pub(crate) struct Frame {
    runs: RefCell<Vec<Drawn>>,
}

pub(crate) struct Hit {
    pub(crate) run: Range<usize>,
    pub(crate) caret: usize,
    pub(crate) under: usize,
}

fn distance(at: Pixels, from: Pixels, to: Pixels) -> Pixels {
    (from - at).max(at - to).max(px(0.0))
}

impl Drawn {
    fn distance(&self, at: Point<Pixels>) -> (Pixels, Pixels) {
        let bounds = self.layout.bounds();
        let left = bounds.left().max(self.clip.left());
        let right = bounds.right().min(self.clip.right());
        (
            distance(at.y, bounds.top(), bounds.bottom()),
            distance(at.x, left, right),
        )
    }

    fn hit(&self, at: Point<Pixels>) -> Hit {
        let rows = rows(&self.layout, self.align);
        let row = rows.iter().find(|row| at.y < row.bottom()).or(rows.last());
        let place = |local: usize| (self.run.start + local).min(self.run.end);
        Hit {
            run: self.run.clone(),
            caret: place(row.map_or(0, |row| row.caret(at.x))),
            under: place(row.map_or(0, |row| row.under(at.x))),
        }
    }
}

impl Frame {
    pub(crate) fn hit(&self, at: Point<Pixels>) -> Option<Hit> {
        let runs = self.runs.borrow();
        let (first, last) = (runs.first()?, runs.last()?);
        let edge = |run: &Drawn, place: usize| Hit {
            run: run.run.clone(),
            caret: place,
            under: place,
        };
        if at.y < first.layout.bounds().top() {
            return Some(edge(first, first.run.start));
        }
        if runs.iter().all(|run| at.y > run.layout.bounds().bottom()) {
            return Some(edge(last, last.run.end));
        }
        runs.iter()
            .min_by_key(|run| run.distance(at))
            .map(|run| run.hit(at))
    }

    pub(crate) fn link_at(&self, at: Point<Pixels>) -> Option<SharedString> {
        self.runs.borrow().iter().find_map(|run| {
            if !run.clip.contains(&at) {
                return None;
            }
            run.links
                .iter()
                .find(|link| {
                    rects(&run.layout, run.align, &link.range)
                        .iter()
                        .any(|rect| rect.contains(&at))
                })
                .map(|link| link.url.clone())
        })
    }

    pub(crate) fn bounds_of(&self, range: &Range<usize>) -> Option<Bounds<Pixels>> {
        self.runs
            .borrow()
            .iter()
            .flat_map(|run| {
                rects(&run.layout, run.align, &within(range, &run.run))
                    .into_iter()
                    .map(move |rect| rect.intersect(&run.clip))
            })
            .filter(|rect| !rect.is_empty())
            .reduce(|all, rect| all.union(&rect))
    }

    pub(crate) fn covers(&self, range: &Range<usize>, at: Point<Pixels>) -> bool {
        self.runs.borrow().iter().any(|run| {
            run.clip.contains(&at)
                && rects(&run.layout, run.align, &within(range, &run.run))
                    .iter()
                    .any(|rect| rect.contains(&at))
        })
    }
}

fn within(range: &Range<usize>, run: &Range<usize>) -> Range<usize> {
    let local = |at: usize| at.clamp(run.start, run.end) - run.start;
    local(range.start)..local(range.end)
}

pub(crate) struct Selecting {
    runs: Rc<[Range<usize>]>,
    codes: IntoIter<Spans>,
    next: usize,
    selected: Range<usize>,
    dimmed: Range<usize>,
    frame: Rc<Frame>,
    copying: Copying,
}

impl Selecting {
    pub(crate) fn new(
        flat: &Flat,
        codes: Vec<Spans>,
        selected: Option<Range<usize>>,
        frame: Rc<Frame>,
        copying: Copying,
    ) -> Self {
        Self {
            runs: flat.runs.clone(),
            codes: codes.into_iter(),
            next: 0,
            selected: selected.unwrap_or_default(),
            dimmed: 0..0,
            frame,
            copying,
        }
    }

    pub(crate) fn dim(&mut self, dimmed: Range<usize>) {
        self.dimmed = dimmed;
    }

    pub(crate) fn copied_by_button(&self, block: AnyElement) -> AnyElement {
        let last = self.next.checked_sub(1);
        match last.and_then(|last| self.runs.get(last)) {
            Some(run) => self.copying.frame(block, run.clone()),
            None => block,
        }
    }

    pub(crate) fn next_run(&mut self) -> Range<usize> {
        let run = self.runs.get(self.next).cloned().unwrap_or_default();
        self.next += 1;
        run
    }

    pub(crate) fn plain(&mut self, text: SharedString) -> Vec<AnyElement> {
        let run = self.next_run();
        let marked = within(&self.selected, &run);
        let spans = self.codes.next().unwrap_or_default();
        let styled = styled_code(text, &spans, self.dimmed.clone(), marked);
        let probe = self.probe(&styled, run, Vec::new());
        vec![styled.into_any_element(), probe]
    }

    pub(crate) fn styled(
        &self,
        run: Range<usize>,
        text: String,
        runs: Vec<TextRun>,
        links: Vec<Link>,
        codes: Vec<Range<usize>>,
    ) -> AnyElement {
        let marked = within(&self.selected, &run);
        let runs = mark(runs, &marked, palette().select_text.into());
        let styled = StyledText::new(text).with_runs(runs);
        let backing = code_backing(styled.layout(), codes);
        let probe = self.probe(&styled, run, links);
        let text = div().w_full().children(backing).child(styled);
        text.child(probe).into_any_element()
    }

    fn probe(&self, styled: &StyledText, run: Range<usize>, links: Vec<Link>) -> AnyElement {
        let layout = styled.layout().clone();
        let placed = layout.clone();
        let links: Rc<[Link]> = links.into();
        let targets = links.clone();
        let frame = self.frame.clone();
        canvas(
            move |_, window, _| {
                let align = window.text_style().text_align;
                let text = window.insert_hitbox(placed.bounds(), HitboxBehavior::Normal);
                let over: Vec<_> = targets
                    .iter()
                    .flat_map(|link| rects(&placed, align, &link.range))
                    .map(|rect| window.insert_hitbox(rect, HitboxBehavior::Normal))
                    .collect();
                (text, over)
            },
            move |_, (text, over), window, _| {
                window.set_cursor_style(CursorStyle::IBeam, &text);
                for link in &over {
                    window.set_cursor_style(CursorStyle::PointingHand, link);
                }
                frame.runs.borrow_mut().push(Drawn {
                    layout,
                    align: window.text_style().text_align,
                    run,
                    clip: window.content_mask().bounds,
                    links,
                });
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_0()
        .into_any_element()
    }
}

fn mark(runs: Vec<TextRun>, marked: &Range<usize>, color: Hsla) -> Vec<TextRun> {
    if marked.is_empty() {
        return runs;
    }
    let mut out = Vec::with_capacity(runs.len() + 2);
    let mut start = 0;
    for run in runs {
        let end = start + run.len;
        let from = marked.start.clamp(start, end);
        let to = marked.end.clamp(start, end);
        for (len, lit) in [(from - start, false), (to - from, true), (end - to, false)] {
            if len > 0 {
                let mut part = run.clone();
                part.len = len;
                if lit {
                    part.background_color = Some(color);
                }
                out.push(part);
            }
        }
        start = end;
    }
    out
}
