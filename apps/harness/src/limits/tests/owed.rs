use super::{NOW, told, with_week};
use crate::limits::{BETWEEN_CHECKS_MS, Known, LimitsProblem};

fn fails_when_due(known: &mut Known, at: u64) -> bool {
    let wants = known.wants_check(at);
    if wants {
        known.begins(at);
        known.ends(Err(LimitsProblem::Failed), at);
    }
    wants
}

#[test]
fn an_owed_check_that_fails_is_tried_three_times_more_and_an_unowed_one_not() {
    let mut known = with_week(NOW + 100 * BETWEEN_CHECKS_MS);
    let mut at = NOW;
    known.begins(at);
    known.ends(Err(LimitsProblem::Failed), at);
    assert!(!known.wants_check(at + BETWEEN_CHECKS_MS));

    for _ in 0..2 {
        known.owes();
        for _ in 0..4 {
            assert!(!known.wants_check(at + BETWEEN_CHECKS_MS - 1));
            assert_eq!(known.looks_again_in(at), Some(BETWEEN_CHECKS_MS));
            at += BETWEEN_CHECKS_MS;
            assert!(fails_when_due(&mut known, at));
        }
        assert!(!known.wants_check(at + BETWEEN_CHECKS_MS));
    }
}

#[test]
fn a_failed_check_after_a_reset_is_tried_again_until_one_succeeds() {
    let mut known = with_week(NOW + BETWEEN_CHECKS_MS);
    let first = NOW + 2 * BETWEEN_CHECKS_MS;
    assert!(fails_when_due(&mut known, first));
    let second = first + BETWEEN_CHECKS_MS;
    assert!(known.wants_check(second));
    known.begins(second);
    known.ends(Ok(told(Vec::new())), second);
    assert!(!known.wants_check(second + BETWEEN_CHECKS_MS));
}

#[test]
fn a_refresh_that_fails_uses_up_no_retry() {
    let mut known = with_week(NOW + 100 * BETWEEN_CHECKS_MS);
    known.owes();
    for _ in 0..5 {
        known.begins(NOW + 1);
        known.ends(Err(LimitsProblem::Failed), NOW + 1);
    }
    let mut at = NOW + 1;
    for _ in 0..4 {
        at += BETWEEN_CHECKS_MS;
        assert!(fails_when_due(&mut known, at));
    }
    assert!(!known.wants_check(at + BETWEEN_CHECKS_MS));
}

#[test]
fn a_turn_that_ends_during_a_failing_check_starts_the_count_anew() {
    let mut known = with_week(NOW + 100 * BETWEEN_CHECKS_MS);
    known.owes();
    let mut at = NOW + BETWEEN_CHECKS_MS;
    known.begins(at);
    known.owes();
    known.ends(Err(LimitsProblem::Failed), at);
    for _ in 0..4 {
        at += BETWEEN_CHECKS_MS;
        assert!(fails_when_due(&mut known, at));
    }
    assert!(!known.wants_check(at + BETWEEN_CHECKS_MS));
}

#[test]
fn a_missing_sign_in_is_not_tried_again_by_itself() {
    let mut known = with_week(NOW + 100 * BETWEEN_CHECKS_MS);
    known.owes();
    let at = NOW + BETWEEN_CHECKS_MS;
    known.begins(at);
    known.ends(Err(LimitsProblem::SignIn), at);
    assert!(!known.wants_check(at + BETWEEN_CHECKS_MS));
}

#[test]
fn a_check_that_is_cut_off_stays_owed_until_it_is_due() {
    let mut known = with_week(NOW + 100 * BETWEEN_CHECKS_MS);
    known.owes();
    known.begins(NOW + 1);
    known.is_cut_off();
    assert!(!known.wants_check(NOW + 2));
    assert_eq!(known.looks_again_in(NOW), Some(BETWEEN_CHECKS_MS));
    assert!(known.wants_check(NOW + BETWEEN_CHECKS_MS));
}
