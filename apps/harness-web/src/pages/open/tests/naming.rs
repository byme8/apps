use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

use super::folders::{FRONT, Folders, header};
use crate::pages::open::{Asked, read};
use crate::pages::serve::Shelf;
use crate::store::tests::support::png;

#[test]
fn a_name_keeps_its_question_and_its_place_and_cannot_leave_its_attribute() {
    let folders = Folders::new();
    folders.write("work/site/a&\"b.svg", "<svg/>");
    folders.write(
        "work/site/a.css",
        "@import 'b.css'; p { background: url( ../../work/c.png?x ) }",
    );
    folders.write("work/site/b.css", "p {}");
    folders.write("work/c.png", png());
    let page = folders.opened(
        "work/site/page.html",
        r##"<img src="a&amp;&quot;b.svg?a=1&amp;copy=2&quot;)#icon"><link rel=stylesheet href=a.css><img src=gone.png><img src="../../secret.png">"##,
    );

    let picture = format!(
        "{}0/site/a%26%22b.svg?a=1&amp;copy=2%22%29#icon",
        page.prefix
    );
    assert!(
        page.html.contains(&format!(r#"<img src="{picture}">"#)),
        "{}",
        page.html
    );
    assert!(page.html.contains("<img src=gone.png>"));
    assert!(page.gives("0/site/a%26%22b.svg?a=1&copy=2"));
    let css = page.text("0/site/a.css");
    assert!(css.contains(&format!("@import \"{}0/site/b.css\"", page.prefix)));
    assert!(css.contains(&format!("url(\"{}0/c.png?x\")", page.prefix)));
}

#[test]
fn only_scripts_and_fonts_are_given_to_any_origin() {
    let folders = Folders::new();
    folders.write("work/site/a.js", "1");
    folders.write("work/site/a.woff2", "font");
    folders.write("work/site/a.css", "p {}");
    folders.write("work/site/a.svg", "<svg/>");
    let page = folders.opened("work/site/page.html", "<p>");
    let is_shared = |path: &str| {
        let answer = page.answer(path);
        assert_eq!(answer.status, 200);
        header(&answer, "Access-Control-Allow-Origin").is_some()
    };

    assert!(is_shared("0/site/a.js") && is_shared("0/site/a.woff2"));
    for other in ["0/site/a.css", "0/site/a.svg", "0/site/page.html"] {
        assert!(!is_shared(other), "{other}");
    }
}

#[test]
fn what_a_page_names_is_watched_also_when_it_is_missing() {
    let folders = Folders::new();
    folders.write("work/site/a.css", "@import 'gone.css';");
    folders.write(
        "work/site/page.html",
        r#"<link rel=stylesheet href=a.css><img src="../../gone.png"><img src=/etc/gone.png>"#,
    );
    let asked = Asked {
        source: PathBuf::from("site/page.html"),
        folder: folders.0.file("work"),
        copy: None,
    };
    let place = Shelf::with_addresses(FRONT).place();
    let reading = read(&asked, place, &AtomicBool::new(false)).expect("a page");

    let css = folders.real("work/site/a.css");
    let gone = folders.real("work/site").join("gone.css");
    assert_eq!(Vec::from_iter(reading.watched), [css, gone]);
}
