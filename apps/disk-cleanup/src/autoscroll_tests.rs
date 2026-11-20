use super::{advance, velocity};

#[test]
fn pointer_inside_the_dead_zone_does_not_scroll() {
    assert_eq!(velocity(0.0), 0.0);
    assert_eq!(velocity(8.0), 0.0);
    assert_eq!(velocity(-8.0), 0.0);
}

#[test]
fn speed_grows_with_distance_and_follows_the_direction() {
    assert_eq!(velocity(18.0), 100.0);
    assert_eq!(velocity(-18.0), -100.0);
    assert!(velocity(108.0) > velocity(18.0));
}

#[test]
fn scrolling_stops_at_both_ends() {
    assert_eq!(advance(10.0, 100.0, 0.05, 500.0), 15.0);
    assert_eq!(advance(498.0, 100.0, 0.05, 500.0), 500.0);
    assert_eq!(advance(2.0, -100.0, 0.05, 500.0), 0.0);
    assert_eq!(advance(0.0, 100.0, 0.05, -4.0), 0.0);
}
