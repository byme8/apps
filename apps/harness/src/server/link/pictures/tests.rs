use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde_json::json;

use super::keep;
use crate::server::event::{ToolPatch, Update};
use crate::store::images;
use crate::store::tests::support::{Scratch, png};
use crate::thread::ThreadId;

fn kept(scratch: &Scratch, images: &[String]) -> ToolPatch {
    let said = json!({ "event": "tool", "data": { "id": "t1", "images": images } });
    let mut update: Update = serde_json::from_value(said).expect("an update");
    keep(scratch.path(), ThreadId(7), &mut update);
    match update {
        Update::Tool(patch) => patch,
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_picture_of_a_tool_becomes_a_file_of_its_thread() {
    let scratch = Scratch::new();
    let patch = kept(&scratch, &[STANDARD.encode(png())]);

    let files = patch.kept.expect("a kept picture");
    assert!(files[0].0.starts_with("7-"), "{}", files[0].0);
    let file = images::folder_in(scratch.path()).join(&files[0].0);
    assert_eq!(std::fs::read(file).expect("the file"), png());
    assert!(patch.images.is_empty());
}

#[test]
fn what_is_no_picture_is_left_out() {
    let scratch = Scratch::new();

    assert!(
        kept(&scratch, &["%%".into(), STANDARD.encode("text")])
            .kept
            .is_none()
    );
}
