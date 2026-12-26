use crate::thread::message::{ImageFile, Message};

#[test]
fn a_message_is_in_a_text_only_as_whole_lines() {
    // TEST_POINT: a short message must not count as typed because a word of the text holds it
    let ok = Message::plain("ok");

    assert!(!ok.has_lines_in("look into it"));
    assert!(ok.has_lines_in("ok\nlook into it"));
    assert!(ok.has_lines_in("look into it\nok"));
    assert!(ok.has_lines_in("ok"));
}

#[test]
fn a_message_of_pictures_only_is_in_any_text() {
    // TEST_POINT: without words only the pictures decide whether it is in the message box
    let pictured = Message {
        text: String::new(),
        images: vec![ImageFile("1-1.png".to_string())],
        ..Message::default()
    };

    assert!(pictured.has_lines_in("look into it"));
    assert!(pictured.has_lines_in(""));
}
