use super::support::Sample;
use crate::symbols::language::Parsers;

const RUST: &str = "//! About\n\nuse std::fmt;\n\n/// A link.\n#[derive(Debug)]\npub struct Link {\n    port: u16,\n}\n\nimpl Link {\n    const MOST: u16 = 3;\n\n    // Sends.\n    pub fn send(&self) -> u16 {\n        self.port\n    }\n}\n\nmod inner {\n    fn deep() {}\n}\n\nmacro_rules! m { () => {} }\n";
const SCRIPT: &str = "import { a } from \"a\";\n\nexport class Room {\n  size = 1;\n\n  open(): number {\n    return this.size;\n  }\n}\n\nconsole.log(a);\n\ntest(\"sends\", () => {\n  a();\n});\n";

fn joined(path: &str, source: &str) -> String {
    let symbols = Parsers::default().parse(path, source).expect("symbols");
    let mut pieces: Vec<_> = symbols.iter().flat_map(|symbol| symbol.pieces()).collect();
    pieces.sort_by_key(|piece| piece.start);
    pieces.into_iter().map(|piece| &source[piece]).collect()
}

#[test]
fn every_line_of_a_file_belongs_to_one_of_its_symbols() {
    assert_eq!(joined("link.rs", RUST), RUST);
    assert_eq!(joined("room.ts", SCRIPT), SCRIPT);
}

#[test]
fn a_container_shows_its_members_without_their_bodies() {
    let sample = Sample::of(&[("room.ts", SCRIPT)]);

    let room = sample.read("room.ts#Room");
    let open = sample.read("room.ts#Room::open");

    assert!(room.contains("open"), "{room}");
    assert!(!room.contains("return this.size"), "{room}");
    assert!(open.contains("return this.size"), "{open}");
}

#[test]
fn uses_lists_whole_words_and_counts_the_others() {
    let sample = Sample::of(&[(
        "a.rs",
        "fn one() { land(); }\n\nfn two() { landed(); }\n\nfn three() { on_land(); }\n",
    )]);

    let exact = sample.index.uses(&sample.place(), "land", false, 0);
    let all = sample.index.uses(&sample.place(), "land", true, 0);

    let exact = exact.expect("an answer");
    assert!(
        exact.starts_with("1 symbol · 2 partial\n") && exact.contains("a.rs#one"),
        "{exact}"
    );
    let all = all.expect("an answer");
    assert!(all.starts_with("3 symbols"), "{all}");
}

#[test]
fn the_pages_of_a_search_hold_every_row_once() {
    let source: String = (0..60)
        .map(|at| format!("fn serve_{at:02}() {{}}\n\n"))
        .collect();
    let sample = Sample::of(&[("a.rs", &source)]);

    let pages: Vec<String> = [0, 26, 51]
        .into_iter()
        .map(|from| sample.index.search(&sample.place(), "serve", from))
        .map(|page| page.expect("a page"))
        .collect();

    assert!(pages[0].starts_with("1-25 of 60 symbols · next from: 26"));
    assert!(!pages[2].contains("next from"));
    let all = pages.concat();
    for at in 0..60 {
        let address = format!("a.rs#serve_{at:02} ");
        assert_eq!(all.matches(&address).count(), 1, "{address}");
    }
}

#[test]
fn a_file_that_changed_on_disk_is_read_as_it_is_now() {
    let sample = Sample::of(&[("a.rs", "fn one() { 1; }\n")]);
    assert!(sample.read("a.rs#one").contains("1;"));

    sample
        .scratch
        .write("a.rs", "fn one() { 1; }\n\nfn two() { 22; }\n");

    assert!(sample.read("a.rs#two").contains("22;"));
}

#[test]
fn an_outline_leaves_room_for_the_line_on_what_was_left_out() {
    let source: String = (0..900)
        .map(|at| format!("fn number_{at:03}() {{}}\n"))
        .collect();
    let sample = Sample::of(&[("a.rs", &source)]);

    let outline = sample
        .index
        .outline(&sample.place(), &["a.rs".to_string()], 0);

    let outline = outline.expect("an outline");
    assert!(outline.contains("next from"));
    assert!(outline.chars().count() <= 7_900);
}

#[test]
fn a_name_with_a_number_of_its_own_does_not_hide_a_double() {
    let source = "test(\"a\", () => {\n  first();\n});\n\ntest(\"a\", () => {\n  second();\n});\n\ntest(\"a~2\", () => {\n  third();\n});\n";
    let sample = Sample::of(&[("a.ts", source)]);

    let names: Vec<String> = Parsers::default()
        .parse("a.ts", source)
        .expect("symbols")
        .into_iter()
        .map(|symbol| symbol.name)
        .collect();

    assert_eq!(names.len(), 3);
    let texts: Vec<String> = names
        .iter()
        .map(|name| sample.read(&format!("a.ts#{name}")))
        .collect();
    for call in ["first()", "second()", "third()"] {
        let holding = texts.iter().filter(|text| text.contains(call)).count();
        assert_eq!(holding, 1, "{call} in {names:?}");
    }
}
