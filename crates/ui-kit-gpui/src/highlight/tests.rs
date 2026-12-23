use std::path::Path;

use super::{Lang, LineSpans, highlight, language_for_path};
use crate::syntax::SyntaxRole;

fn role_at(spans: &[LineSpans], line: usize, col: usize) -> Option<SyntaxRole> {
    spans[line]
        .iter()
        .find(|(r, _)| r.contains(&col))
        .map(|&(_, role)| role)
}

fn lang(path: &str) -> Option<Lang> {
    language_for_path(Path::new(path))
}

#[test]
fn extensions_map_to_languages() {
    let cases = [
        ("a.rs", Lang::Rust),
        ("a.cs", Lang::CSharp),
        ("a.csx", Lang::CSharp),
        ("a.ts", Lang::TypeScript),
        ("a.mts", Lang::TypeScript),
        ("a.cts", Lang::TypeScript),
        ("a.tsx", Lang::Tsx),
        ("a.js", Lang::JavaScript),
        ("a.mjs", Lang::JavaScript),
        ("a.cjs", Lang::JavaScript),
        ("a.jsx", Lang::JavaScript),
        ("a.json", Lang::Json),
        ("a.jsonc", Lang::Json),
        ("a.toml", Lang::Toml),
        ("a.md", Lang::Markdown),
        ("a.markdown", Lang::Markdown),
        ("Cargo.lock", Lang::Toml),
        ("dir/sub/CARGO.LOCK", Lang::Toml),
        ("UPPER.RS", Lang::Rust),
        ("a.py", Lang::Python),
        ("a.pyi", Lang::Python),
        ("a.yaml", Lang::Yaml),
        ("a.yml", Lang::Yaml),
    ];
    for (path, expected) in cases {
        assert_eq!(lang(path), Some(expected), "{path}");
    }
}

#[test]
fn unknown_paths_have_no_language() {
    for path in ["a.txt", "noext", "a.lock", ".gitignore", "dir/"] {
        assert_eq!(lang(path), None, "{path}");
    }
}

#[test]
fn every_language_builds_and_highlights_something() {
    let samples = [
        (Lang::Rust, "fn main() {}\n"),
        (Lang::CSharp, "class A { }\n"),
        (Lang::TypeScript, "const a: number = 1;\n"),
        (Lang::Tsx, "const a = <div/>;\n"),
        (Lang::JavaScript, "const a = 1;\n"),
        (Lang::Json, "{\"a\": 1}\n"),
        (Lang::Toml, "a = 1\n"),
        (Lang::Markdown, "# Title\n"),
        (Lang::Bash, "ls src/list\n"),
        (Lang::Python, "def f(): pass\n"),
        (Lang::Yaml, "a: 1\n"),
    ];
    assert_eq!(samples.len(), Lang::ALL.len());
    for (l, text) in samples {
        assert!(!highlight(l, text)[0].is_empty(), "{l:?}");
    }
}

#[test]
fn rust_roles() {
    let s = highlight(Lang::Rust, "fn main() { let x = 42; } // note\n");
    assert_eq!(role_at(&s, 0, 0), Some(SyntaxRole::Keyword));
    assert_eq!(role_at(&s, 0, 3), Some(SyntaxRole::Function));
    assert_eq!(role_at(&s, 0, 20), Some(SyntaxRole::Constant));
    assert_eq!(role_at(&s, 0, 27), Some(SyntaxRole::Comment));
    assert_eq!(role_at(&s, 0, 9), None);
}

#[test]
fn csharp_roles() {
    let s = highlight(Lang::CSharp, "public class Foo { string s = \"hi\"; }\n");
    assert_eq!(role_at(&s, 0, 0), Some(SyntaxRole::Keyword));
    assert_eq!(role_at(&s, 0, 7), Some(SyntaxRole::Keyword));
    assert_eq!(role_at(&s, 0, 30), Some(SyntaxRole::String));
}

#[test]
fn tsx_roles() {
    let s = highlight(Lang::Tsx, "const a = <div className=\"x\">{1}</div>;\n");
    assert_eq!(role_at(&s, 0, 0), Some(SyntaxRole::Keyword));
    assert_eq!(role_at(&s, 0, 11), Some(SyntaxRole::Tag));
    assert_eq!(role_at(&s, 0, 26), Some(SyntaxRole::String));
}

#[test]
fn json_roles() {
    let s = highlight(Lang::Json, "{\"key\": \"val\", \"n\": 7}\n");
    assert_eq!(role_at(&s, 0, 2), Some(SyntaxRole::Property));
    assert_eq!(role_at(&s, 0, 10), Some(SyntaxRole::String));
    assert_eq!(role_at(&s, 0, 20), Some(SyntaxRole::Number));
}

#[test]
fn toml_roles() {
    let s = highlight(Lang::Toml, "[package]\nname = \"x\"\nn = 3\n# c\n");
    assert_eq!(role_at(&s, 1, 0), Some(SyntaxRole::Property));
    assert_eq!(role_at(&s, 1, 8), Some(SyntaxRole::String));
    assert_eq!(role_at(&s, 2, 4), Some(SyntaxRole::Number));
    assert_eq!(role_at(&s, 3, 0), Some(SyntaxRole::Comment));
}

#[test]
fn python_roles() {
    let s = highlight(
        Lang::Python,
        "def load(n: int):\n    return \"a\" + str(7)  # c\n",
    );
    assert_eq!(role_at(&s, 0, 0), Some(SyntaxRole::Keyword));
    assert_eq!(role_at(&s, 0, 4), Some(SyntaxRole::Function));
    assert_eq!(role_at(&s, 0, 12), Some(SyntaxRole::Type));
    assert_eq!(role_at(&s, 1, 4), Some(SyntaxRole::Keyword));
    assert_eq!(role_at(&s, 1, 12), Some(SyntaxRole::String));
    assert_eq!(role_at(&s, 1, 21), Some(SyntaxRole::Number));
    assert_eq!(role_at(&s, 1, 25), Some(SyntaxRole::Comment));
}

#[test]
fn yaml_roles() {
    let s = highlight(
        Lang::Yaml,
        "name: \"x\"\ncount: 3\non: true\nitems: [a]\n# c\n",
    );
    assert_eq!(role_at(&s, 0, 0), Some(SyntaxRole::Property));
    assert_eq!(role_at(&s, 0, 7), Some(SyntaxRole::String));
    assert_eq!(role_at(&s, 1, 7), Some(SyntaxRole::Number));
    assert_eq!(role_at(&s, 2, 4), Some(SyntaxRole::Constant));
    assert_eq!(role_at(&s, 3, 8), Some(SyntaxRole::String));
    assert_eq!(role_at(&s, 4, 0), Some(SyntaxRole::Comment));
}

#[test]
fn crlf_input_keeps_spans_inside_the_line_content() {
    let lf = highlight(Lang::Rust, "fn a() {}\nlet x = 1;\n");
    let crlf = highlight(Lang::Rust, "fn a() {}\r\nlet x = 1;\r\n");
    assert_eq!(lf, crlf);
    let text = "// c\r\nfn b() {}\r\n";
    for (line, spans) in text.lines().zip(highlight(Lang::Rust, text)) {
        assert!(
            spans.iter().all(|(r, _)| r.end <= line.len()),
            "{line:?} {spans:?}"
        );
    }
}

#[test]
fn multiline_tokens_are_split_per_line() {
    let s = highlight(Lang::Rust, "/* a\nb */ fn f() {}\n");
    assert_eq!(s[0], [(0..4, SyntaxRole::Comment)]);
    assert_eq!(s[1][0], (0..4, SyntaxRole::Comment));
}

#[test]
fn line_count_matches_str_lines() {
    for text in [
        "",
        "a",
        "a\n",
        "a\n\nb",
        "a\n\n",
        "\n\n\n",
        "fn a() {}\r\n\r\nfn b() {}",
        "é\nü\n日本",
    ] {
        assert_eq!(
            highlight(Lang::Rust, text).len(),
            text.lines().count(),
            "{text:?}"
        );
    }
}

#[test]
fn unicode_offsets_are_bytes_within_the_line() {
    let s = highlight(Lang::Rust, "let s = \"é日\"; // ü\n");
    assert_eq!(role_at(&s, 0, 8), Some(SyntaxRole::String));
    let comment = s[0].last().unwrap();
    assert_eq!(comment.1, SyntaxRole::Comment);
    assert_eq!(comment.0.end, "let s = \"é日\"; // ü".len());
}
