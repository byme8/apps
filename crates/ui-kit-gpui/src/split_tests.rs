use gpui::Axis;

use super::{SplitSize, SplitState};
use crate::theme::stroke::HAIRLINE;

fn ratio() -> SplitState {
    SplitState::ratio(Axis::Horizontal, 0.5, 100.0, 80.0)
}

fn fixed() -> SplitState {
    SplitState::fixed(Axis::Vertical, 200.0, 100.0, 80.0)
}

fn top(total: f32) -> f32 {
    (total - HAIRLINE - 80.0).round()
}

#[test]
fn ratio_drag_clamps_to_min_first() {
    let s = ratio();
    s.drag_to(10.0, 500.0);
    assert_eq!(s.size(), SplitSize::Ratio(100.0 / 500.0));
}

#[test]
fn ratio_drag_clamps_to_min_second() {
    let s = ratio();
    s.drag_to(10_000.0, 500.0);
    assert_eq!(s.size(), SplitSize::Ratio(top(500.0) / 500.0));
}

#[test]
fn fixed_drag_clamps_to_both_minimums() {
    let s = fixed();
    s.drag_to(-5.0, 500.0);
    assert_eq!(s.size(), SplitSize::Fixed(100.0));
    s.drag_to(10_000.0, 500.0);
    assert_eq!(s.size(), SplitSize::Fixed(top(500.0)));
}

#[test]
fn drag_inside_the_range_is_rounded_and_keeps_the_kind() {
    let s = fixed();
    s.drag_to(250.4, 500.0);
    assert_eq!(s.size(), SplitSize::Fixed(250.0));
    let r = ratio();
    r.drag_to(250.0, 500.0);
    assert_eq!(r.size(), SplitSize::Ratio(0.5));
}

#[test]
fn container_smaller_than_both_minimums_keeps_the_first_minimum() {
    // TEST_POINT: min_first wins when the two minimums do not fit, so the first pane never collapses below it.
    let s = fixed();
    s.drag_to(500.0, 150.0);
    assert_eq!(s.size(), SplitSize::Fixed(100.0));
}

#[test]
fn ratio_drag_in_an_empty_container_does_not_divide_by_zero() {
    let s = ratio();
    s.drag_to(0.0, 0.0);
    match s.size() {
        SplitSize::Ratio(r) => assert!(r.is_finite()),
        other => panic!("kind changed: {other:?}"),
    }
}

#[test]
fn reset_restores_the_default() {
    let s = ratio();
    s.drag_to(400.0, 500.0);
    assert_ne!(s.size(), SplitSize::Ratio(0.5));
    s.reset();
    assert_eq!(s.size(), SplitSize::Ratio(0.5));
    let f = fixed();
    f.set_size(SplitSize::Fixed(333.0));
    f.reset();
    assert_eq!(f.size(), SplitSize::Fixed(200.0));
}

#[test]
fn size_round_trips_through_set_size_and_is_shared_by_clones() {
    let s = ratio();
    let c = s.clone();
    for size in [SplitSize::Ratio(0.25), SplitSize::Fixed(321.0)] {
        s.set_size(size);
        assert_eq!(s.size(), size);
        assert_eq!(c.size(), size);
    }
    assert!(!s.dragging());
}
