use super::Trigger;
use crate::commands::Store;

#[test]
fn index_round_trips_every_trigger() {
    for trigger in Trigger::ALL {
        assert_eq!(Trigger::from_index(trigger.index()), trigger);
    }
    assert_eq!(Trigger::from_index(99), Trigger::AltSpace);
}

#[test]
fn settings_file_without_a_trigger_keeps_alt_space() {
    let store: Store = serde_json::from_str("{}").unwrap();
    assert_eq!(store.trigger, Trigger::AltSpace);
}

#[test]
fn chosen_trigger_survives_the_settings_file() {
    let mut store = Store::default();
    store.trigger = Trigger::WinKey;
    let text = serde_json::to_string(&store).unwrap();
    let back: Store = serde_json::from_str(&text).unwrap();
    assert_eq!(back.trigger, Trigger::WinKey);
}
