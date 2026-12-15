use super::*;

fn text_of(bytes: &[u8]) -> Option<String> {
    wrap(bytes.to_vec()).text()
}

fn utf16(s: &str, big: bool) -> Vec<u8> {
    let mut bytes = if big {
        vec![0xFE, 0xFF]
    } else {
        vec![0xFF, 0xFE]
    };
    for u in s.encode_utf16() {
        bytes.extend(if big {
            u.to_be_bytes()
        } else {
            u.to_le_bytes()
        });
    }
    bytes
}

#[test]
fn utf8_plain() {
    let c = wrap("héllo\n".as_bytes().to_vec());
    assert!(!c.binary);
    assert_eq!(c.text().as_deref(), Some("héllo\n"));
}

#[test]
fn utf8_bom_is_stripped() {
    let mut bytes = vec![0xEF, 0xBB, 0xBF];
    bytes.extend("abc".as_bytes());
    assert_eq!(text_of(&bytes).as_deref(), Some("abc"));
}

#[test]
fn utf16_le_and_be_are_text_despite_nul_bytes() {
    for big in [false, true] {
        let c = wrap(utf16("a日\u{1f600}\n", big));
        assert!(!c.binary);
        assert_eq!(c.text().as_deref(), Some("a日\u{1f600}\n"));
    }
}

#[test]
fn nul_without_bom_is_binary() {
    let c = wrap(b"PK\x03\x04\0\0data".to_vec());
    assert!(c.binary);
    assert!(c.text().is_none());
}

#[test]
fn nul_after_the_scan_window_is_not_detected() {
    let mut bytes = vec![b'a'; 8000];
    bytes.push(0);
    assert!(!is_binary(&bytes));
}

#[test]
fn non_utf8_is_lossy() {
    assert_eq!(text_of(&[b'f', 0xFF, b'o']).as_deref(), Some("f\u{FFFD}o"));
}

#[test]
fn empty_and_lone_surrogate() {
    assert_eq!(text_of(b"").as_deref(), Some(""));
    assert_eq!(
        text_of(&[0xFF, 0xFE, 0x00, 0xD8]).as_deref(),
        Some("\u{FFFD}")
    );
}

#[test]
fn size_parsing() {
    assert_eq!(parse_size("42\n").unwrap(), 42);
    assert!(parse_size("x").is_err());
}
