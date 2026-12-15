use ui_kit_gpui::commit_graph::{CommitGraph, GraphRow, OTHER_COLOR, Segment, Span};

type History = Vec<(u32, Vec<u32>)>;

fn graph(history: &[(u32, Vec<u32>)]) -> CommitGraph<u32> {
    let mut g = CommitGraph::new();
    g.extend(history.iter().cloned());
    g
}

fn rows(g: &CommitGraph<u32>) -> Vec<GraphRow> {
    (0..g.len()).map(|i| g.row(i).unwrap()).collect()
}

fn has(row: &GraphRow, from: u8, to: u8, span: Span) -> bool {
    row.segments
        .iter()
        .any(|s| s.from == from && s.to == to && s.span == span)
}

fn seg(row: &GraphRow, span: Span) -> Vec<(u8, u8)> {
    row.segments
        .iter()
        .filter(|s| s.span == span)
        .map(|s: &Segment| (s.from, s.to))
        .collect()
}

fn busy_history() -> History {
    (0..60u32)
        .rev()
        .map(|i| {
            let mut parents = if i == 0 { vec![] } else { vec![i - 1] };
            if i % 4 == 0 && i >= 3 {
                parents.push(i - 3);
            }
            if i % 7 == 0 && i >= 6 {
                parents.push(i - 6);
            }
            (i, parents)
        })
        .collect()
}

#[test]
fn linear_history_uses_one_lane() {
    let g = graph(&[(3, vec![2]), (2, vec![1]), (1, vec![0]), (0, vec![])]);
    assert_eq!(g.width(), 1);
    assert_eq!(g.active_lanes(), 0);
    for r in rows(&g) {
        assert_eq!(r.lane, 0);
        assert!(!r.merge);
    }
    assert_eq!(seg(&g.row(1).unwrap(), Span::Top), vec![(0, 0)]);
    assert_eq!(seg(&g.row(1).unwrap(), Span::Bottom), vec![(0, 0)]);
}

#[test]
fn root_and_tip_flags() {
    let g = graph(&[(3, vec![2]), (2, vec![1]), (1, vec![]), (9, vec![])]);
    let flags: Vec<(bool, bool)> = rows(&g).iter().map(|r| (r.tip, r.root)).collect();
    assert_eq!(
        flags,
        vec![(true, false), (false, false), (false, true), (true, true)]
    );
    assert_eq!(g.row(3).unwrap().lane, 0);
    assert!(g.row(4).is_none());
}

#[test]
fn fork_and_merge_use_two_lanes_and_flag_the_merge() {
    let g = graph(&[(10, vec![1, 2]), (1, vec![0]), (2, vec![0]), (0, vec![])]);
    let r = rows(&g);
    assert_eq!(g.width(), 2);
    assert!(r[0].merge && r[0].tip && r[0].lane == 0);
    assert!(has(&r[0], 0, 0, Span::Bottom) && has(&r[0], 0, 1, Span::Bottom));
    assert_eq!((r[1].lane, r[1].merge), (0, false));
    assert!(has(&r[1], 1, 1, Span::Full));
    assert_eq!(r[2].lane, 1);
    assert!(has(&r[2], 0, 0, Span::Full) && has(&r[2], 1, 0, Span::Bottom));
    assert_eq!((r[3].lane, r[3].root), (0, true));
    assert_eq!(g.active_lanes(), 0);
}

#[test]
fn octopus_merge_spreads_parents_over_consecutive_lanes() {
    let mut g = CommitGraph::new();
    g.push(&9, [1, 2, 3, 4]);
    let r = g.row(0).unwrap();
    assert!(r.merge);
    assert_eq!(seg(&r, Span::Bottom), vec![(0, 0), (0, 1), (0, 2), (0, 3)]);
    assert_eq!((g.width(), g.active_lanes()), (4, 4));
}

#[test]
fn criss_cross_merges_join_the_expected_lanes() {
    let g = graph(&[
        (10, vec![1, 2]),
        (11, vec![2, 1]),
        (1, vec![0]),
        (2, vec![0]),
        (0, vec![]),
    ]);
    let r = rows(&g);
    assert_eq!((r[1].lane, r[1].tip, r[1].merge), (2, true, true));
    assert!(has(&r[1], 2, 1, Span::Bottom) && has(&r[1], 2, 0, Span::Bottom));
    assert_eq!((r[2].lane, r[3].lane, r[4].lane), (0, 1, 0));
    assert_eq!(g.width(), 3);
}

#[test]
fn freed_lanes_are_reused_by_the_next_tip() {
    let g = graph(&[(10, vec![1, 2]), (1, vec![]), (7, vec![]), (2, vec![])]);
    let r = rows(&g);
    assert_eq!(r[2].lane, 0);
    assert!(r[2].tip && r[2].root);
    assert!(has(&r[2], 1, 1, Span::Full));
    assert_eq!(g.width(), 2);
}

#[test]
fn first_parent_expected_in_a_right_lane_joins_back_to_the_commit_lane() {
    // TEST_POINT: zed regression; the right lane must close into the commit's lane, not stay open beside it.
    let g = graph(&[(10, vec![1, 2]), (1, vec![2]), (2, vec![])]);
    let r = rows(&g);
    assert!(
        has(&r[1], 1, 1, Span::Top)
            && has(&r[1], 1, 0, Span::Bottom)
            && has(&r[1], 0, 0, Span::Bottom)
    );
    assert!(!has(&r[1], 1, 1, Span::Full));
    assert_eq!(r[2].lane, 0);
    assert!(r[2].segments.iter().all(|s| s.from == 0 && s.to == 0));
    assert_eq!(g.width(), 2);
}

#[test]
fn lanes_past_the_cap_collapse_into_the_last_column_with_the_other_colour() {
    let mut g = CommitGraph::with_lane_cap(3);
    g.extend([
        (0u32, vec![1, 2, 3, 4]),
        (1, vec![]),
        (2, vec![]),
        (3, vec![]),
        (4, vec![]),
    ]);
    let r = rows(&g);
    assert_eq!(g.width(), 3);
    assert_eq!(r[0].segments.len(), 3);
    assert_eq!(r[0].segments[2].to, 2);
    assert_eq!(r[0].segments[2].color, OTHER_COLOR);
    assert_eq!((r[1].lane, r[2].lane), (0, 1));
    assert_ne!(r[2].color, OTHER_COLOR);
    for i in [3, 4] {
        assert_eq!((r[i].lane, r[i].color), (2, OTHER_COLOR));
    }
}

#[test]
fn lane_cap_is_clamped_to_the_supported_range() {
    let mut g = CommitGraph::with_lane_cap(0);
    g.extend([(0u32, vec![1, 2]), (1, vec![]), (2, vec![])]);
    assert_eq!(g.width(), 1);
    assert!(rows(&g).iter().all(|r| r.lane == 0));
}

#[test]
fn rows_never_change_when_more_chunks_are_extended() {
    let history = busy_history();
    let mut g = CommitGraph::new();
    let mut before: Vec<GraphRow> = Vec::new();
    for chunk in history.chunks(7) {
        g.extend(chunk.iter().cloned());
        for (i, old) in before.iter().enumerate() {
            assert_eq!(&g.row(i).unwrap(), old, "row {i} changed");
        }
        before = rows(&g);
    }
    assert_eq!(g.len(), history.len());
}

#[test]
fn chunking_does_not_change_the_result() {
    let history = busy_history();
    let one = graph(&history);
    for size in [1, 3, 11] {
        let mut g = CommitGraph::new();
        for chunk in history.chunks(size) {
            g.extend(chunk.iter().cloned());
        }
        assert_eq!(rows(&g), rows(&one), "chunk size {size}");
        assert_eq!(
            (g.width(), g.segment_count()),
            (one.width(), one.segment_count())
        );
    }
    assert!(one.width() > 1);
}
