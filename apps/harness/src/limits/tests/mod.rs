mod owed;

use super::{
    AFTER_RESET_MS, BETWEEN_CHECKS_MS, Known, LimitWindow, Limits, LimitsProblem, WindowKind,
};

fn window(id: &str, kind: WindowKind) -> LimitWindow {
    LimitWindow {
        id: id.to_string(),
        kind,
        label: id.to_string(),
        used: 10,
        resets_at: None,
        minutes: None,
        model: None,
    }
}

fn told(windows: Vec<LimitWindow>) -> Limits {
    Limits::Windows {
        plan: None,
        windows,
    }
}

fn ids(known: &Known) -> Vec<String> {
    match known.reading.as_ref().map(|reading| &reading.limits) {
        Some(Limits::Windows { windows, .. }) => windows.iter().map(|one| one.id.clone()).collect(),
        _ => Vec::new(),
    }
}

#[test]
fn windows_stand_by_kind_and_then_by_id() {
    let mut known = Known::default();
    let windows = vec![
        window("z", WindowKind::Other),
        window("spend", WindowKind::Monthly),
        window("week_b", WindowKind::Weekly),
        window("week_a", WindowKind::Weekly),
        window("session", WindowKind::Session),
    ];
    known.ends(Ok(told(windows)), 1);
    assert_eq!(ids(&known), ["session", "week_a", "week_b", "spend", "z"]);
}

#[test]
fn a_failed_check_keeps_the_reading_and_the_next_good_one_clears_the_problem() {
    let mut known = Known::default();
    known.ends(Ok(told(vec![window("week", WindowKind::Weekly)])), 1);
    known.ends(Err(LimitsProblem::Failed), 2);
    assert_eq!(known.problem, Some(LimitsProblem::Failed));
    assert_eq!(known.reading.as_ref().map(|reading| reading.at), Some(1));
    assert_eq!(ids(&known), ["week"]);

    known.ends(Ok(Limits::None), 3);
    assert_eq!(known.problem, None);
    assert_eq!(known.reading.map(|reading| reading.at), Some(3));
}

#[test]
fn a_check_is_due_five_minutes_after_the_last_try_or_when_the_clock_went_back() {
    let mut known = Known::default();
    let start = 1_000_000;
    assert!(known.is_due(start));
    known.ends(Err(LimitsProblem::Failed), start);
    assert!(!known.is_due(start));
    assert!(!known.is_due(start + BETWEEN_CHECKS_MS - 1));
    assert!(known.is_due(start + BETWEEN_CHECKS_MS));
    assert!(known.is_due(start - 1));
}

const NOW: u64 = 1_000_000_000;

fn live(id: &str, used: u8, resets_at: Option<u64>) -> LimitWindow {
    LimitWindow {
        used,
        resets_at,
        ..window(id, WindowKind::Weekly)
    }
}

fn used(known: &Known) -> Vec<(String, u8, Option<u64>, Option<u32>)> {
    match known.reading.as_ref().map(|reading| &reading.limits) {
        Some(Limits::Windows { windows, .. }) => windows
            .iter()
            .map(|one| (one.id.clone(), one.used, one.resets_at, one.minutes))
            .collect(),
        _ => Vec::new(),
    }
}

fn with_week(resets_at: u64) -> Known {
    let mut known = Known::default();
    let week = LimitWindow {
        minutes: Some(10_080),
        ..live("week", 60, Some(resets_at))
    };
    known.begins(NOW);
    known.ends(Ok(told(vec![week])), NOW);
    known
}

#[test]
fn a_live_window_keeps_the_reset_and_the_length_that_it_does_not_tell() {
    let mut known = with_week(NOW + 9);
    known.ends(Err(LimitsProblem::Failed), NOW);
    known.hears(vec![live("week", 61, None)], NOW + 5);
    let week = "week".to_string();
    assert_eq!(
        used(&known),
        [(week.clone(), 61, Some(NOW + 9), Some(10_080))]
    );
    assert_eq!(known.problem, Some(LimitsProblem::Failed));
    assert_eq!(known.reading.as_ref().map(|reading| reading.at), Some(NOW));

    known.hears(vec![live("week", 2, Some(NOW + 99))], NOW + 6);
    assert_eq!(used(&known), [(week, 2, Some(NOW + 99), Some(10_080))]);
}

#[test]
fn a_live_window_not_known_before_is_added_in_its_place() {
    let mut known = with_week(NOW + 9);
    known.hears(vec![window("session", WindowKind::Session)], NOW);
    assert_eq!(ids(&known), ["session", "week"]);
}

#[test]
fn a_live_update_after_none_is_ignored() {
    let mut known = Known::default();
    known.ends(Ok(Limits::None), NOW);
    known.hears(vec![live("week", 61, None)], NOW);
    assert_eq!(
        known.reading.map(|reading| reading.limits),
        Some(Limits::None)
    );
}

#[test]
fn a_live_update_makes_the_first_reading_of_its_own_time() {
    let mut known = Known::default();
    known.hears(Vec::new(), NOW);
    assert!(known.reading.is_none());
    known.hears(vec![live("week", 61, None)], NOW);
    assert_eq!(known.reading.as_ref().map(|reading| reading.at), Some(NOW));
    assert_eq!(ids(&known), ["week"]);
    assert!(known.is_due(NOW));
}

#[test]
fn a_window_that_changed_during_a_check_keeps_the_live_value_and_the_others_do_not() {
    let mut known = with_week(NOW + 9);
    known.hears(vec![live("other", 5, None)], NOW);
    known.begins(NOW);
    known.hears(vec![live("week", 62, None)], NOW);
    let answer = vec![live("week", 60, Some(NOW + 50)), live("other", 7, None)];
    known.ends(Ok(told(answer.clone())), NOW + 1);
    let of = |id: &str, used, resets| (id.to_string(), used, resets, None);
    assert_eq!(
        used(&known),
        [of("other", 7, None), of("week", 62, Some(NOW + 50))]
    );

    known.begins(NOW);
    known.ends(Ok(told(answer)), NOW + 2);
    assert_eq!(used(&known)[1].1, 60);
}

#[test]
fn a_reset_that_passes_wants_one_check_and_an_answer_that_is_still_old_no_other() {
    let reset = NOW + 10 * BETWEEN_CHECKS_MS;
    let mut known = with_week(reset);
    let passed = reset + AFTER_RESET_MS;
    assert_eq!(known.looks_again_in(NOW), Some(passed - NOW));
    assert!(!known.wants_check(passed - 1));
    assert!(known.wants_check(passed));
    known.begins(passed);
    assert_eq!(known.looks_again_in(passed), None);
    known.ends(Ok(told(vec![live("week", 60, Some(reset))])), passed);
    assert!(!known.wants_check(passed + 3 * BETWEEN_CHECKS_MS));
    assert_eq!(known.looks_again_in(passed), None);
}

#[test]
fn a_reset_that_passes_soon_after_a_check_waits_until_the_next_is_due() {
    let mut known = with_week(NOW + 1000);
    assert!(!known.wants_check(NOW + 1000 + AFTER_RESET_MS));
    assert_eq!(
        known.looks_again_in(NOW + 5000),
        Some(BETWEEN_CHECKS_MS - 5000)
    );
    assert!(known.wants_check(NOW + BETWEEN_CHECKS_MS));
}
