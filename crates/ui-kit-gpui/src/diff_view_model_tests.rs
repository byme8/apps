use std::collections::HashSet;

use super::*;

fn lines(n: usize, changed: &[usize]) -> (String, String) {
    let old: Vec<String> = (0..n).map(|i| format!("l{i}")).collect();
    let new: Vec<String> = (0..n)
        .map(|i| {
            if changed.contains(&i) {
                "X".into()
            } else {
                format!("l{i}")
            }
        })
        .collect();
    (old.join("\n"), new.join("\n"))
}

fn rows_of(old: &str, new: &str, mode: DiffMode) -> Vec<Row> {
    prepare(old, new).diff.rows(mode)
}

fn row(old: Option<u32>, new: Option<u32>, changed: bool) -> Row {
    Row { old, new, changed }
}

#[test]
fn identical_texts_have_no_changes() {
    let p = prepare("a\nb\n", "a\nb\n");
    assert!(p.diff.blocks.is_empty());
    assert_eq!(p.diff.counts(), (0, 0));
    let rows = p.diff.rows(DiffMode::SideBySide);
    assert_eq!(rows.len(), 2);
    assert!(rows.iter().all(|r| !r.changed && r.old == r.new));
}

#[test]
fn crlf_and_trailing_newline_alone_are_not_changes() {
    // TEST_POINT: `prepare` splits with `lines()`, so line endings and a final newline never show as a diff.
    assert!(prepare("a\r\nb\r\n", "a\nb").diff.blocks.is_empty());
    assert!(prepare("a\nb", "a\nb\n").diff.blocks.is_empty());
    assert!(!prepare("a\nb\n\n", "a\nb\n").diff.blocks.is_empty());
}

#[test]
fn insertion_aligns_with_a_filler_on_the_old_side() {
    let p = prepare("a\nc", "a\nb\nc");
    assert_eq!(
        p.diff.blocks,
        vec![Block {
            old: 1..1,
            new: 1..2
        }]
    );
    assert_eq!(p.diff.counts(), (1, 0));
    let want = vec![
        row(Some(0), Some(0), false),
        row(None, Some(1), true),
        row(Some(1), Some(2), false),
    ];
    assert_eq!(p.diff.rows(DiffMode::SideBySide), want);
    assert_eq!(p.diff.rows(DiffMode::Unified), want);
}

#[test]
fn deletion_aligns_with_a_filler_on_the_new_side() {
    let p = prepare("a\nb\nc", "a\nc");
    assert_eq!(
        p.diff.blocks,
        vec![Block {
            old: 1..2,
            new: 1..1
        }]
    );
    assert_eq!(p.diff.counts(), (0, 1));
    let want = vec![
        row(Some(0), Some(0), false),
        row(Some(1), None, true),
        row(Some(2), Some(1), false),
    ];
    assert_eq!(p.diff.rows(DiffMode::SideBySide), want);
}

#[test]
fn replacement_pairs_lines_side_by_side_and_stacks_them_unified() {
    let p = prepare("a\nx\ny\nc", "a\nz\nc");
    assert_eq!(
        p.diff.blocks,
        vec![Block {
            old: 1..3,
            new: 1..2
        }]
    );
    assert_eq!(
        rows_of("a\nx\ny\nc", "a\nz\nc", DiffMode::SideBySide),
        vec![
            row(Some(0), Some(0), false),
            row(Some(1), Some(1), true),
            row(Some(2), None, true),
            row(Some(3), Some(2), false),
        ]
    );
    assert_eq!(
        rows_of("a\nx\ny\nc", "a\nz\nc", DiffMode::Unified),
        vec![
            row(Some(0), Some(0), false),
            row(Some(1), None, true),
            row(Some(2), None, true),
            row(None, Some(1), true),
            row(Some(3), Some(2), false),
        ]
    );
    assert_eq!(p.diff.old_partner[1], 1);
    assert_eq!(p.diff.old_partner[2], NONE);
    assert_eq!(p.diff.new_partner[1], 1);
}

#[test]
fn collapse_folds_long_runs_and_keeps_three_lines_of_context() {
    let (old, new) = lines(20, &[10]);
    let rows = rows_of(&old, &new, DiffMode::SideBySide);
    let s = shown(&rows, 3, true, &HashSet::new());
    let mut want = vec![Shown::Fold { start: 0, len: 7 }];
    want.extend((7..14).map(Shown::Row));
    want.push(Shown::Fold { start: 14, len: 6 });
    assert_eq!(s, want);
}

#[test]
fn expanding_a_fold_reveals_its_rows() {
    let (old, new) = lines(20, &[10]);
    let rows = rows_of(&old, &new, DiffMode::SideBySide);
    let s = shown(&rows, 3, true, &HashSet::from([0]));
    let mut want: Vec<Shown> = (0..14).map(Shown::Row).collect();
    want.push(Shown::Fold { start: 14, len: 6 });
    assert_eq!(s, want);
    let all = shown(&rows, 3, true, &HashSet::from([0, 14]));
    assert_eq!(all, (0..20).map(Shown::Row).collect::<Vec<_>>());
}

#[test]
fn folds_hide_at_least_min_fold_rows() {
    // TEST_POINT: hiding three rows would cost a fold row to save three, so the threshold is MIN_FOLD.
    let hidden = |gap: usize| {
        let n = gap + 2;
        let (old, new) = lines(n, &[0, n - 1]);
        let rows = rows_of(&old, &new, DiffMode::SideBySide);
        shown(&rows, 3, true, &HashSet::new())
            .iter()
            .filter(|s| matches!(s, Shown::Fold { .. }))
            .count()
    };
    assert_eq!(hidden(9), 0);
    assert_eq!(hidden(10), 1);
}

#[test]
fn without_collapse_or_changes_every_row_is_shown() {
    let (old, new) = lines(20, &[10]);
    let rows = rows_of(&old, &new, DiffMode::SideBySide);
    assert_eq!(shown(&rows, 3, false, &HashSet::new()).len(), 20);
    let same = rows_of(&old, &old, DiffMode::SideBySide);
    assert_eq!(shown(&same, 3, true, &HashSet::new()).len(), 20);
}

#[test]
fn row_to_shown_maps_folded_rows_to_their_fold() {
    let (old, new) = lines(20, &[10]);
    let rows = rows_of(&old, &new, DiffMode::SideBySide);
    let s = shown(&rows, 3, true, &HashSet::new());
    let map = row_to_shown(rows.len(), &s);
    assert!(map[..7].iter().all(|&i| i == 0));
    assert_eq!(map[7], 1);
    assert_eq!(map[10], 4);
    assert!(map[14..].iter().all(|&i| i == 8));
}

#[test]
fn change_starts_are_the_first_shown_index_of_each_block() {
    let (old, new) = lines(30, &[3, 4, 20]);
    let rows = rows_of(&old, &new, DiffMode::SideBySide);
    let flat = shown(&rows, 3, false, &HashSet::new());
    assert_eq!(change_starts(&rows, &flat), vec![3, 20]);
    let folded = shown(&rows, 3, true, &HashSet::new());
    let starts = change_starts(&rows, &folded);
    assert_eq!(starts.len(), 2);
    assert_eq!(folded[starts[0] as usize], Shown::Row(3));
    assert_eq!(folded[starts[1] as usize], Shown::Row(20));
}

#[test]
fn only_a_wholly_added_or_deleted_file_is_pure() {
    assert!(is_pure(&prepare("", "a\nb").diff));
    assert!(is_pure(&prepare("a\nb", "").diff));
    assert!(!is_pure(&prepare("a\nb", "a\nc").diff));
    assert!(!is_pure(&prepare("a", "b").diff));
    assert!(!is_pure(&prepare("", "").diff));
}

#[test]
fn a_pure_add_has_no_filler_rows_when_laid_out_unified() {
    let p = prepare("", "a\nb\nc");
    let rows = p.diff.rows(DiffMode::Unified);
    assert_eq!(rows.len(), 3);
    assert!(
        rows.iter()
            .all(|r| r.old.is_none() && r.new.is_some() && r.changed)
    );
}

#[test]
fn rows_cover_every_line_once_when_repeated_lines_move() {
    let texts: Vec<Vec<&str>> = (0..=5u32)
        .flat_map(|len| {
            (0..1u32 << len).map(move |bits| {
                (0..len)
                    .map(|i| if bits >> i & 1 == 0 { "a" } else { "b" })
                    .collect()
            })
        })
        .collect();
    for (old, new) in texts.iter().flat_map(|o| texts.iter().map(move |n| (o, n))) {
        let diff = Diff::compute(old, new);
        for mode in [DiffMode::Unified, DiffMode::SideBySide] {
            let rows = diff.rows(mode);
            let olds: Vec<u32> = rows.iter().filter_map(|r| r.old).collect();
            let news: Vec<u32> = rows.iter().filter_map(|r| r.new).collect();
            assert!(olds.into_iter().eq(0..old.len() as u32), "{old:?} {new:?}");
            assert!(news.into_iter().eq(0..new.len() as u32), "{old:?} {new:?}");
            for r in rows.iter().filter(|r| !r.changed) {
                let (Some(o), Some(n)) = (r.old, r.new) else {
                    panic!("{old:?} {new:?}")
                };
                assert_eq!(old[o as usize], new[n as usize], "{old:?} {new:?}");
            }
        }
    }
}

#[test]
fn mark_scale_follows_content_not_strip() {
    use crate::diff_view_overview::mark_scale;
    assert_eq!(mark_scale(600.0, 1), crate::diff_view_row::ROW_HEIGHT);
    assert_eq!(mark_scale(600.0, 0), crate::diff_view_row::ROW_HEIGHT);
    assert_eq!(mark_scale(600.0, 1000), 0.6);
    assert!(mark_scale(600.0, 10) * 1.0 <= crate::diff_view_row::ROW_HEIGHT);
}

#[test]
fn overview_click_uses_the_painted_extent() {
    // TEST_POINT: in a short file marks fill only total * ROW_HEIGHT of the strip, so a click on
    // the last mark must map to the end of the file, not to a fraction of the strip height.
    use crate::diff_view_overview::pick_fraction;
    let row = crate::diff_view_row::ROW_HEIGHT;
    assert_eq!(pick_fraction(10.0 * row, 600.0, 10), 1.0);
    assert!((pick_fraction(5.0 * row, 600.0, 10) - 0.5).abs() < 1e-6);
    assert_eq!(pick_fraction(500.0, 600.0, 10), 1.0);
    assert_eq!(pick_fraction(-3.0, 600.0, 10), 0.0);
    assert!((pick_fraction(300.0, 600.0, 1000) - 0.5).abs() < 1e-6);
}

#[test]
fn find_is_ascii_case_insensitive_and_reports_byte_ranges() {
    let hits = find(&["Hello hello", "HELLO", "none"], "hello");
    assert_eq!(hits, vec![(0, 0..5), (0, 6..11), (1, 0..5)]);
}

#[test]
fn find_without_a_query_or_overlap() {
    assert!(find(&["abc"], "").is_empty());
    assert_eq!(find(&["aaaa"], "aa"), vec![(0, 0..2), (0, 2..4)]);
}

#[test]
fn find_folds_only_ascii_so_ranges_stay_on_char_boundaries() {
    assert_eq!(find(&["\u{c9}a"], "a"), vec![(0, 2..3)]);
    assert!(find(&["\u{c9}"], "\u{e9}").is_empty());
}
