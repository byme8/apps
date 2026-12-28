use super::super::model::{Mark, Row};

struct Subtree {
    level: usize,
    count: usize,
    mark: Mark,
    can_settle: bool,
}

impl Row {
    pub fn is_folded(&self) -> bool {
        self.folded && self.below > 0
    }

    pub fn shown_mark(&self) -> Mark {
        if self.is_folded() {
            self.mark.max(self.mark_below)
        } else {
            self.mark
        }
    }
}

pub fn count_below(rows: &mut [Row]) {
    let mut later: Vec<Subtree> = Vec::new();
    for row in rows.iter_mut().rev() {
        while let Some(below) = later.pop_if(|next| next.level > row.level) {
            row.below += below.count;
            row.mark_below = row.mark_below.max(below.mark);
            row.settles_below |= below.can_settle;
        }
        later.push(Subtree {
            level: row.level,
            count: row.below + 1,
            mark: row.mark.max(row.mark_below),
            can_settle: row.settles_below || row.can_settle(),
        });
    }
}

pub fn find_parents(rows: &mut [Row]) {
    let mut above = Vec::new();
    for row in rows {
        above.truncate(row.level);
        row.parent = above.last().copied();
        above.push(row.id);
    }
}

pub fn shown(rows: &[Row]) -> Vec<usize> {
    let mut shown = Vec::new();
    let mut at = 0;
    while let Some(row) = rows.get(at) {
        shown.push(at);
        at += 1 + if row.is_folded() { row.below } else { 0 };
    }
    shown
}
