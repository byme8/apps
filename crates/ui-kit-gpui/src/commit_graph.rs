pub use crate::commit_graph_paint::{
    CommitGraphRow, LANE_WIDTH, MERGE_RADIUS, NODE_RADIUS, RING_RADIUS, commit_graph_row,
    lane_color,
};
pub use crate::commit_graph_rows::{GraphRow, MAX_LANES, OTHER_COLOR, Segment, Span};
use crate::commit_graph_rows::{MERGE, ROOT, Row, Rows, TIP};

struct Slot<K> {
    expect: K,
    color: u32,
}

pub struct CommitGraph<K> {
    lanes: Vec<Option<Slot<K>>>,
    next_color: u32,
    out: Rows,
    hits: Vec<usize>,
}

impl<K: PartialEq> Default for CommitGraph<K> {
    fn default() -> Self {
        CommitGraph::with_lane_cap(MAX_LANES)
    }
}

impl<K: PartialEq> CommitGraph<K> {
    pub fn new() -> Self {
        CommitGraph::default()
    }

    pub fn with_lane_cap(cap: usize) -> Self {
        CommitGraph {
            lanes: Vec::new(),
            next_color: 0,
            out: Rows {
                rows: Vec::new(),
                segments: Vec::new(),
                cap: cap.clamp(1, MAX_LANES),
                width: 0,
            },
            hits: Vec::new(),
        }
    }

    pub fn len(&self) -> usize {
        self.out.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.out.rows.is_empty()
    }

    pub fn width(&self) -> usize {
        self.out.width
    }

    pub fn active_lanes(&self) -> usize {
        self.lanes.iter().filter(|l| l.is_some()).count()
    }

    pub fn segment_count(&self) -> usize {
        self.out.segments.len()
    }

    pub fn extend<P: IntoIterator<Item = K>>(&mut self, chunk: impl IntoIterator<Item = (K, P)>) {
        for (id, parents) in chunk {
            self.push(&id, parents);
        }
    }

    pub fn push(&mut self, id: &K, parents: impl IntoIterator<Item = K>) {
        let start = self.out.segments.len();
        let mut hits = std::mem::take(&mut self.hits);
        hits.clear();
        for (i, slot) in self.lanes.iter().enumerate() {
            match slot {
                Some(s) if s.expect == *id => hits.push(i),
                Some(s) => self.out.emit(start, i, i, s.color, Span::Full),
                None => {}
            }
        }
        let (lane, color) = match hits.first() {
            Some(&l) => (l, self.lanes[l].as_ref().map_or(0, |s| s.color)),
            None => (self.free_from(0), self.new_color()),
        };
        for &h in &hits {
            let c = self.lanes[h].take().map_or(color, |s| s.color);
            self.out.emit(start, h, lane, c, Span::Top);
        }
        let mut flags = if hits.is_empty() { TIP } else { 0 };
        let mut parents = parents.into_iter();
        match parents.next() {
            None => flags |= ROOT,
            Some(first) => match self.find(&first) {
                Some(m) if m > lane && m + 1 < self.out.cap => {
                    let other = self.lanes[m].take().map_or(color, |s| s.color);
                    self.out.split_full(start, m, other);
                    self.out.emit(start, m, lane, other, Span::Bottom);
                    self.lanes[lane] = Some(Slot {
                        expect: first,
                        color,
                    });
                    self.out.emit(start, lane, lane, color, Span::Bottom);
                }
                Some(m) => self.out.emit(start, lane, m, color, Span::Bottom),
                None => {
                    self.lanes[lane] = Some(Slot {
                        expect: first,
                        color,
                    });
                    self.out.emit(start, lane, lane, color, Span::Bottom);
                }
            },
        }
        for p in parents {
            flags |= MERGE;
            match self.find(&p) {
                Some(m) => {
                    let c = self.lanes[m].as_ref().map_or(color, |s| s.color);
                    self.out.emit(start, lane, m, c, Span::Bottom);
                }
                None => {
                    let m = self.free_from(lane + 1);
                    let c = self.new_color();
                    self.lanes[m] = Some(Slot {
                        expect: p,
                        color: c,
                    });
                    self.out.emit(start, lane, m, c, Span::Bottom);
                }
            }
        }
        while self.lanes.last().is_some_and(|l| l.is_none()) {
            self.lanes.pop();
        }
        let (vlane, vcolor) = self.out.visible(lane, color);
        self.out.width = self.out.width.max(usize::from(vlane) + 1);
        self.out.rows.push(Row {
            start: start as u32,
            lane: vlane,
            color: vcolor,
            flags,
        });
        self.hits = hits;
    }

    pub fn row(&self, index: usize) -> Option<GraphRow> {
        let r = *self.out.rows.get(index)?;
        let end = self
            .out
            .rows
            .get(index + 1)
            .map_or(self.out.segments.len(), |n| n.start as usize);
        Some(GraphRow {
            lane: r.lane,
            color: r.color,
            merge: r.flags & MERGE != 0,
            root: r.flags & ROOT != 0,
            tip: r.flags & TIP != 0,
            segments: self.out.segments[r.start as usize..end]
                .iter()
                .map(|&v| Segment::unpack(v))
                .collect(),
        })
    }

    fn find(&self, id: &K) -> Option<usize> {
        self.lanes
            .iter()
            .position(|l| l.as_ref().is_some_and(|s| s.expect == *id))
    }

    fn free_from(&mut self, from: usize) -> usize {
        let free = |l: &Option<Slot<K>>| l.is_none();
        let right = self
            .lanes
            .iter()
            .skip(from)
            .position(free)
            .map(|i| i + from);
        if let Some(i) = right.or_else(|| self.lanes.iter().position(free)) {
            return i;
        }
        self.lanes.push(None);
        self.lanes.len() - 1
    }

    fn new_color(&mut self) -> u32 {
        let c = self.next_color;
        self.next_color = self.next_color.wrapping_add(1);
        c
    }
}
