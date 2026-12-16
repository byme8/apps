use gpui::Rgba;

use super::*;

#[test]
fn intra_marks_only_the_changed_word() {
    let (old, new) = intra("let x = foo(1);", "let x = bar(1);");
    assert_eq!(old, vec![8..11]);
    assert_eq!(new, vec![8..11]);
}

#[test]
fn intra_of_unrelated_lines_marks_nothing() {
    // TEST_POINT: lines sharing under MIN_SHARED are rewrites; marking every word would be noise.
    assert_eq!(
        intra("alpha beta", "0123456789 !!"),
        (Vec::new(), Vec::new())
    );
}

#[test]
fn intra_skips_lines_above_the_char_limit() {
    let long = format!("{} foo", "a ".repeat(MAX_WORD_DIFF_CHARS));
    let other = format!("{} bar", "a ".repeat(MAX_WORD_DIFF_CHARS));
    assert_eq!(intra(&long, &other), (Vec::new(), Vec::new()));
    let small = intra("a foo", "a bar");
    assert_eq!(small.0, vec![2..5]);
}

#[test]
fn intra_limit_counts_chars_not_bytes() {
    // TEST_POINT: a 4200-byte line of 2-byte chars is under the char limit and is still diffed.
    let old = format!("{}foo", "\u{e9} ".repeat(1400));
    let new = format!("{}bar", "\u{e9} ".repeat(1400));
    assert!(old.len() > MAX_WORD_DIFF_CHARS && old.chars().count() < MAX_WORD_DIFF_CHARS);
    let (o, n) = intra(&old, &new);
    assert_eq!(o, vec![old.len() - 3..old.len()]);
    assert_eq!(n, vec![new.len() - 3..new.len()]);
}

#[test]
fn columns_expand_tabs_to_the_next_stop() {
    assert_eq!(columns("abc"), 3);
    assert_eq!(columns("\tab"), 6);
    assert_eq!(columns("a\tb"), 5);
    assert_eq!(columns("a\u{e9}b"), 3);
}

#[test]
fn window_of_ascii_is_a_plain_slice() {
    assert_eq!(window("hello world", 2, 5), (2..7, 2));
    assert_eq!(window("abc", 1, 100), (1..3, 1));
    assert_eq!(window("abc", 5, 3), (3..3, 3));
}

#[test]
fn window_never_splits_a_multibyte_char() {
    let line = "a\u{e9}\u{4e2d}b\u{1f600}c\td";
    for from in 0..12 {
        for count in 0..12 {
            let (r, col) = window(line, from, count);
            assert!(
                line.is_char_boundary(r.start) && line.is_char_boundary(r.end),
                "{from},{count}: {r:?}"
            );
            assert!(r.start <= r.end && col <= from.max(columns(line)));
        }
    }
    assert_eq!(window("a\u{e9}b", 1, 1), (1..3, 1));
}

#[test]
fn window_maps_columns_to_bytes_across_tabs() {
    assert_eq!(window("a\tb", 4, 2), (2..3, 4));
    // TEST_POINT: a tab straddling the left edge is included whole, starting at its own column.
    assert_eq!(window("\tab", 2, 4), (0..3, 0));
}

#[test]
fn styled_expands_tabs_and_remaps_ranges() {
    let red = Rgba {
        r: 1.0,
        g: 0.0,
        b: 0.0,
        a: 1.0,
    };
    let (text, out) = styled("a\tb", 0..3, 0, &[], &[(2..3, red)]);
    assert_eq!(text.as_ref(), "a   b");
    assert_eq!(out.len(), 1);
    assert_eq!(out[0].0, 4..5);
    assert!(out[0].1.background_color.is_some());
}

#[test]
fn styled_pads_tabs_from_the_window_start_column() {
    let (text, _) = styled("\tb", 0..2, 2, &[], &[]);
    assert_eq!(text.as_ref(), "  b");
}

#[test]
fn styled_ranges_inside_a_char_never_panic_or_split_it() {
    let c = Rgba {
        r: 0.0,
        g: 1.0,
        b: 0.0,
        a: 1.0,
    };
    for range in [1..2, 0..1, 1..3] {
        let span = StyleSpan {
            range,
            color: c.into(),
        };
        let (text, out) = styled("\u{e9}\u{e9}", 0..4, 0, &[span], &[]);
        assert!(
            out.iter()
                .all(|(r, _)| text.is_char_boundary(r.start) && text.is_char_boundary(r.end))
        );
    }
}
