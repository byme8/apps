use serde::Deserialize;

use crate::thread::mention;

const CASES: &str = include_str!("../../../web/test/composer/mentions.json");

#[derive(Deserialize)]
struct Written {
    path: String,
    mention: String,
}

#[derive(Deserialize)]
struct Cases {
    written: Vec<Written>,
}

fn cases() -> Cases {
    serde_json::from_str(CASES).expect("the table of mentions")
}

#[test]
fn a_path_is_written_as_the_table_says() {
    for case in cases().written {
        assert_eq!(mention::write(&case.path), case.mention);
    }
}
