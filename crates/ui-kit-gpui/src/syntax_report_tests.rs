use super::*;
use crate::suite;
use crate::theme::hex;

#[test]
fn built_in_colours_pass_on_both_palettes() {
    // TEST_POINT: the shipped syntax colours must produce no warning in check-colors.
    for (colors, palette) in [
        (SyntaxColors::DARK, suite::DARK),
        (SyntaxColors::LIGHT, suite::LIGHT),
    ] {
        let report = contrast_report(&colors, &palette);
        assert_eq!(report.len(), SyntaxRole::ALL.len() - 1);
        assert!(report.iter().all(|r| r.passes()));
    }
}

#[test]
fn a_low_contrast_colour_is_flagged_with_its_lowest_surface() {
    // TEST_POINT: a colour nearly equal to the background must fail and name the surface it fails on.
    let mut colors = SyntaxColors::DARK;
    colors.set(SyntaxRole::Keyword, suite::DARK.canvas);
    let report = contrast_report(&colors, &suite::DARK);
    let bad: Vec<_> = report.iter().filter(|r| !r.passes()).collect();
    assert_eq!(bad.len(), 1);
    assert_eq!(bad[0].role, SyntaxRole::Keyword);
    let (value, on) = bad[0].lowest();
    assert!(value < bad[0].min && ["canvas", "panel"].contains(&on));
    assert_eq!(bad[0].min, 4.5);
}

#[test]
fn comments_use_the_relaxed_minimum() {
    // TEST_POINT: a colour between 3:1 and 4.5:1 passes for a comment and fails for a keyword.
    let mut colors = SyntaxColors::DARK;
    let grey = hex(0x6A6A6A);
    colors.set(SyntaxRole::Comment, grey);
    colors.set(SyntaxRole::Keyword, grey);
    let report = contrast_report(&colors, &suite::DARK);
    let of = |role| report.iter().find(|r| r.role == role).unwrap();
    assert!(of(SyntaxRole::Comment).passes());
    assert!(!of(SyntaxRole::Keyword).passes());
}
