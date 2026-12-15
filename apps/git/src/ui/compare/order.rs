use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet};

use crate::git::compare::Comparison;
use crate::git::record::Commit;

use super::load::CommitRow;

fn topo(rows: Vec<CommitRow>) -> Vec<CommitRow> {
    let order = {
        let index: HashMap<&str, usize> = rows
            .iter()
            .enumerate()
            .map(|(i, r)| (r.commit.hash.as_str(), i))
            .collect();
        let parents = |i: usize| {
            rows[i]
                .commit
                .parents
                .iter()
                .filter_map(|p| index.get(p.as_str()).copied())
        };
        let mut children = vec![0usize; rows.len()];
        for i in 0..rows.len() {
            parents(i).for_each(|j| children[j] += 1);
        }
        let mut ready: BinaryHeap<Reverse<usize>> = (0..rows.len())
            .filter(|&i| children[i] == 0)
            .map(Reverse)
            .collect();
        let mut order = Vec::with_capacity(rows.len());
        while let Some(Reverse(i)) = ready.pop() {
            order.push(i);
            for j in parents(i) {
                children[j] -= 1;
                if children[j] == 0 {
                    ready.push(Reverse(j));
                }
            }
        }
        order
    };
    let mut slots: Vec<Option<CommitRow>> = rows.into_iter().map(Some).collect();
    order.into_iter().filter_map(|i| slots[i].take()).collect()
}

pub(super) fn split(
    comparison: &Comparison,
    left: &HashSet<String>,
) -> (Vec<CommitRow>, Vec<CommitRow>) {
    let row = |c: &Commit, equivalent| CommitRow {
        commit: c.clone(),
        equivalent,
    };
    let mut a: Vec<CommitRow> = comparison.only_a.iter().map(|c| row(c, false)).collect();
    let mut b: Vec<CommitRow> = comparison.only_b.iter().map(|c| row(c, false)).collect();
    for c in &comparison.equivalent {
        let side = if left.contains(&c.hash) {
            &mut a
        } else {
            &mut b
        };
        side.push(row(c, true));
    }
    (topo(a), topo(b))
}
