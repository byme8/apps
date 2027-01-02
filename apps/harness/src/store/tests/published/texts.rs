use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::store::conversation::StoredToolBody;
use crate::store::conversation::sub_agents::Step;
use crate::thread::unsent::Unsent;

const TOOL_BODIES: [&str; 3] = [
    include_str!("texts/tool-body-1.json"),
    include_str!("texts/tool-body-2.json"),
    include_str!("texts/tool-body-3.json"),
];
const SUB_AGENTS: [&str; 4] = [
    include_str!("texts/sub-agent-1.json"),
    include_str!("texts/sub-agent-2.json"),
    include_str!("texts/sub-agent-3.json"),
    include_str!("texts/sub-agent-4.json"),
];
const UNSENT: [&str; 1] = [include_str!("texts/unsent-1.json")];

fn check<T: Serialize + DeserializeOwned>(what: &str, samples: &[&str]) {
    let mut written = String::new();
    for (number, sample) in (1..).zip(samples) {
        let value: T = serde_json::from_str(sample)
            .unwrap_or_else(|e| panic!("{what}-{number}.json is no longer readable: {e}"));
        written = serde_json::to_string(&value).expect("its text");
    }
    let newest = samples.last().map(|sample| sample.trim_end());
    assert_eq!(
        Some(written.as_str()),
        newest,
        "{what} is now written differently: keep its samples as they are and add this text as a new one"
    );
}

#[test]
fn texts_kept_inside_records_stay_readable() {
    // TEST_POINT: these texts carry no version, so a renamed or new required field would lose them unseen
    check::<StoredToolBody>("tool-body", &TOOL_BODIES);
    check::<Vec<Step>>("sub-agent", &SUB_AGENTS);
    check::<Unsent>("unsent", &UNSENT);
}
