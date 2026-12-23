use super::{Lang, MAX_BYTES, MAX_LINE_CHARS, highlight_text};

const LINE: &str = "let a = 1;\n";

#[test]
fn the_first_word_of_a_fence_names_the_language() {
    // TEST_POINT: agents write attributes after the language and mix the case, and both must still colour
    let cases = [
        ("rust", Some(Lang::Rust)),
        ("rust,ignore", Some(Lang::Rust)),
        ("ts twoslash", Some(Lang::TypeScript)),
        ("js{1,3}", Some(Lang::JavaScript)),
        ("tsx:src/App.tsx", Some(Lang::Tsx)),
        ("  C# ", Some(Lang::CSharp)),
        ("JSON", Some(Lang::Json)),
        ("console", Some(Lang::Bash)),
        ("python", Some(Lang::Python)),
        ("py", Some(Lang::Python)),
        ("Python3", Some(Lang::Python)),
        ("yaml", Some(Lang::Yaml)),
        ("yml", Some(Lang::Yaml)),
        ("mermaid rust", None),
        ("rusty", None),
        ("", None),
    ];
    for (fence, expected) in cases {
        assert_eq!(Lang::from_fence(fence), expected, "{fence:?}");
    }
}

#[test]
fn a_text_over_the_byte_limit_stays_plain() {
    // TEST_POINT: a large file read by the agent must not hold up the window while it is coloured
    let fits = LINE.repeat(MAX_BYTES / LINE.len());
    let too_long = LINE.repeat(MAX_BYTES / LINE.len() + 1);
    assert!(!highlight_text(Lang::Rust, &fits).is_empty());
    assert!(highlight_text(Lang::Rust, &too_long).is_empty());
}

#[test]
fn a_text_with_a_line_over_the_limit_stays_plain() {
    // TEST_POINT: the limit is in characters, so a line of Cyrillic text is not cut short at half of it
    let line = |count: usize| format!("{LINE}//{}", "ї".repeat(count - 2));
    assert!(!highlight_text(Lang::Rust, &line(MAX_LINE_CHARS)).is_empty());
    assert!(highlight_text(Lang::Rust, &line(MAX_LINE_CHARS + 1)).is_empty());
}
