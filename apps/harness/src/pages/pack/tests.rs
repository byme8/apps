use std::fs::{self, File};
use std::os::unix::fs::symlink;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;

use super::source::Unread;
use super::{GIVEN_UP, MOST, ONE_OF_BOTH, Packed, Packer, Way, html, pack};
use crate::server::harness_call::ShownPage;
use crate::store::tests::support::{Scratch, png};

const PAGE: &str = "work/site/page.html";
const SECRET: &str = "the secret";

struct Folders(Scratch);

impl Folders {
    fn new() -> Self {
        let scratch = Scratch::new();
        fs::create_dir_all(scratch.file("work/site")).expect("the folder of the page");
        Self(scratch)
    }

    fn write(&self, name: &str, bytes: impl AsRef<[u8]>) {
        let file = self.0.file(name);
        fs::create_dir_all(file.parent().expect("a folder")).expect("a folder of the test's own");
        fs::write(file, bytes).expect("a file of the test's own");
    }

    fn sized(&self, name: &str, length: usize) {
        let file = File::create(self.0.file(name)).expect("a file of the test's own");
        file.set_len(length as u64).expect("a long file");
    }

    fn thread(&self) -> PathBuf {
        self.0.file("work")
    }

    fn ask(&self, html: Option<&str>, path: Option<&str>) -> Result<Packed, String> {
        let page = ShownPage {
            title: "A page".to_string(),
            html: html.map(str::to_string),
            path: path.map(str::to_string),
            pin: false,
        };
        pack(&page, &self.thread(), &AtomicBool::new(false))
    }

    fn packed(&self, html: &str) -> Packed {
        self.write(PAGE, html);
        self.ask(None, Some("site/page.html")).expect("a page")
    }

    fn problem(&self, path: &str) -> Option<String> {
        self.ask(None, Some(path)).err()
    }
}

fn data(mime: &str, bytes: impl AsRef<[u8]>) -> String {
    format!("data:{mime};base64,{}", STANDARD.encode(bytes))
}

#[test]
fn a_picture_beside_the_page_is_put_into_it() {
    let folders = Folders::new();
    folders.write("work/site/a b.png", png());

    let packed =
        folders.packed(r#"<img src="a%20b.png?v=1"><img src="https://example.com/a.png">"#);

    let picture = data("image/png", png());
    let expected = format!(r#"<img src="{picture}"><img src="https://example.com/a.png">"#);
    assert_eq!(packed.html, expected);
    assert_eq!(packed.left_out, [""; 0]);
    assert_eq!(packed.source, Some(folders.0.file(PAGE)));
}

#[test]
fn a_page_given_as_html_finds_its_files_in_the_folder_of_the_thread() {
    let folders = Folders::new();
    folders.write("work/a.png", png());

    let packed = folders
        .ask(Some(r#"<img src="a.png">"#), None)
        .expect("a page");

    assert!(packed.html.contains(&data("image/png", png())));
    assert_eq!(packed.source, None);
}

#[test]
fn a_style_sheet_is_followed_relative_to_its_own_file() {
    let folders = Folders::new();
    folders.write("work/site/css/more/b.png", png());
    folders.write("work/site/css/more/b.css", "p { background: url(b.png) }");
    folders.write("work/site/css/a.css", r#"@import "more/b.css";"#);

    let packed = folders.packed(r#"<link rel="stylesheet" href="css/a.css">"#);

    let picture = data("image/png", png());
    let inner = data(
        "text/css",
        format!("p {{ background: url(\"{picture}\") }}"),
    );
    let outer = data("text/css", format!("@import \"{inner}\";"));
    assert!(packed.html.contains(&outer));
    assert_eq!(packed.left_out, [""; 0]);
}

#[test]
fn a_missing_picture_is_named_and_the_page_is_shown_without_it() {
    let folders = Folders::new();

    let packed = folders.packed(r#"<h1>Title</h1><img src="gone.png">"#);

    assert_eq!(packed.html, r#"<h1>Title</h1><img src="gone.png">"#);
    assert_eq!(packed.left_out, ["gone.png: it was not found"]);
}

#[test]
fn files_outside_the_folders_and_hidden_ones_are_refused() {
    let folders = Folders::new();
    folders.write("secret.txt", SECRET);
    folders.write("secret.css", SECRET);
    folders.write("work/.env", SECRET);
    folders.write("work/site/.git/a.css", SECRET);
    symlink(
        folders.0.file("secret.css"),
        folders.0.file("work/site/link.css"),
    )
    .expect("a link");
    let outside = "it lies outside the folder of the page and of the thread";
    let hidden = "it is hidden or in a hidden folder";
    let refused = [
        ("../../secret.txt", outside),
        ("..&#47;../secret.css", outside),
        ("%2E%2E/../secret.css", outside),
        ("link.css", outside),
        ("../.env", hidden),
        (".git/a.css", hidden),
    ];

    for (named, why) in refused {
        let packed = folders.packed(&format!(r#"<link rel="stylesheet" href="{named}">"#));

        assert!(packed.html.contains(named), "{named}");
        assert!(!packed.html.contains(&STANDARD.encode(SECRET)), "{named}");
        let [left_out] = &packed.left_out[..] else {
            panic!("{named}: {:?}", packed.left_out);
        };
        assert!(left_out.ends_with(why), "{left_out}");
    }
}

#[test]
fn a_file_of_the_wrong_kind_is_refused() {
    let folders = Folders::new();
    folders.write("work/site/notes.txt", SECRET);

    let packed = folders.packed(r#"<img src="notes.txt">"#);

    assert_eq!(packed.left_out, ["notes.txt: it is not a picture"]);
}

#[test]
fn a_page_takes_ten_megabytes_of_files_together() {
    let folders = Folders::new();
    folders.sized("work/site/a.png", MOST / 2 + 1);
    folders.sized("work/site/b.png", MOST / 2 + 1);

    let packed = folders.packed(r#"<img src="a.png"><img src="b.png">"#);

    let too_big = "b.png: it is too big: a page may take 10 MB of files";
    assert_eq!(packed.left_out, [too_big]);
}

#[test]
fn a_page_that_cannot_be_shown_is_answered_with_a_sentence() {
    let folders = Folders::new();
    folders.sized("work/big.html", MOST + 1);
    folders.write("work/.hidden/page.html", "<p>");
    folders.write("work/notes.txt", SECRET);
    symlink(
        folders.0.file("work/notes.txt"),
        folders.0.file("work/link.html"),
    )
    .expect("a link");
    symlink(
        folders.0.file("work/.hidden/page.html"),
        folders.0.file("work/shown.html"),
    )
    .expect("a link");

    for (path, why) in [
        ("big.html", Unread::TooBig),
        (".hidden/page.html", Unread::Hidden),
        ("shown.html", Unread::Hidden),
        ("notes.txt", Unread::NotHtml),
        ("link.html", Unread::NotHtml),
    ] {
        assert_eq!(folders.problem(path), Some(why.to_agent()), "{path}");
    }
    let gone = folders.problem("gone.html").expect("a refusal");
    assert!(gone.ends_with("gone.html was not found, so nothing was shown."));
    let neither = folders.ask(None, None).err();
    assert_eq!(neither.as_deref(), Some(ONE_OF_BOTH));
}

const LONG: usize = 100_000;
const SOON: Duration = Duration::from_secs(4);

fn long_pages() -> [String; 3] {
    let style = |css: &str| format!("<style>{}</style>", css.repeat(LONG));
    [
        style("/* a comment */ "),
        style("p { background: url(data:image/png;base64,AAAA) } "),
        format!(r#"<img src="{}">"#, "&".repeat(LONG * 10)),
    ]
}

#[test]
fn the_time_to_pack_grows_with_the_length_of_a_page_only() {
    let folders = Folders::new();
    for html in long_pages() {
        let start = Instant::now();

        let packed = folders.ask(Some(&html), None).expect("a page");

        assert!(start.elapsed() < SOON, "{:?}", start.elapsed());
        assert!(packed.html.len() >= html.len());
    }
}

#[test]
fn a_page_that_was_given_up_is_not_packed_to_its_end() {
    let folders = Folders::new();
    let is_given_up = AtomicBool::new(true);
    let mut packer = Packer::new(folders.thread(), Vec::new(), Way::Data, &is_given_up);

    let packed = html::packed("<p>one</p><p>two</p>", &mut packer);
    assert!(packed.is_err_and(|problem| problem.contains(GIVEN_UP)));

    let css = "p { background: url(gone.png) }";
    assert_eq!(packer.css(css, &folders.thread(), 0), css);
    assert!(packer.left_out.is_empty());
}
