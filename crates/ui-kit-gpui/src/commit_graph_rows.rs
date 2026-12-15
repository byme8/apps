pub const MAX_LANES: usize = 255;
pub const OTHER_COLOR: u8 = u8::MAX;
const COLOR_CYCLE: u32 = 240;

pub(crate) const MERGE: u8 = 1;
pub(crate) const ROOT: u8 = 2;
pub(crate) const TIP: u8 = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Span {
    Full,
    Top,
    Bottom,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Segment {
    pub from: u8,
    pub to: u8,
    pub color: u8,
    pub span: Span,
}

impl Segment {
    fn pack(self) -> u32 {
        let span = match self.span {
            Span::Full => 0,
            Span::Top => 1,
            Span::Bottom => 2,
        };
        u32::from(self.from) | u32::from(self.to) << 8 | u32::from(self.color) << 16 | span << 24
    }

    pub(crate) fn unpack(v: u32) -> Segment {
        Segment {
            from: v as u8,
            to: (v >> 8) as u8,
            color: (v >> 16) as u8,
            span: match v >> 24 {
                0 => Span::Full,
                1 => Span::Top,
                _ => Span::Bottom,
            },
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GraphRow {
    pub lane: u8,
    pub color: u8,
    pub merge: bool,
    pub root: bool,
    pub tip: bool,
    pub segments: Vec<Segment>,
}

#[derive(Clone, Copy)]
pub(crate) struct Row {
    pub start: u32,
    pub lane: u8,
    pub color: u8,
    pub flags: u8,
}

pub(crate) struct Rows {
    pub rows: Vec<Row>,
    pub segments: Vec<u32>,
    pub cap: usize,
    pub width: usize,
}

impl Rows {
    pub fn visible(&self, lane: usize, color: u32) -> (u8, u8) {
        let last = self.cap - 1;
        if lane >= last {
            (last as u8, OTHER_COLOR)
        } else {
            (lane as u8, (color % COLOR_CYCLE) as u8)
        }
    }

    pub fn emit(&mut self, start: usize, from: usize, to: usize, color: u32, span: Span) {
        let (f, fc) = self.visible(from, color);
        let (t, tc) = self.visible(to, color);
        let color = if fc == OTHER_COLOR || tc == OTHER_COLOR {
            OTHER_COLOR
        } else {
            fc
        };
        let packed = Segment {
            from: f,
            to: t,
            color,
            span,
        }
        .pack();
        if color == OTHER_COLOR && self.segments[start..].contains(&packed) {
            return;
        }
        self.width = self.width.max(usize::from(f.max(t)) + 1);
        self.segments.push(packed);
    }

    pub fn split_full(&mut self, start: usize, lane: usize, color: u32) {
        let (l, c) = self.visible(lane, color);
        let full = Segment {
            from: l,
            to: l,
            color: c,
            span: Span::Full,
        }
        .pack();
        if let Some(s) = self.segments[start..].iter_mut().find(|s| **s == full) {
            *s = Segment {
                span: Span::Top,
                ..Segment::unpack(full)
            }
            .pack();
        }
    }
}
