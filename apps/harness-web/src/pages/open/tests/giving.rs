use std::sync::atomic::AtomicBool;

use super::folders::{FRONT, Folders, SECRET, header};
use crate::pages::open::{Asked, read};
use crate::pages::serve::Shelf;
use crate::store::tests::support::png;

#[test]
fn a_page_gets_the_files_of_its_folder_and_no_others() {
    let folders = Folders::new();
    folders.write("work/site/a b.png", png());
    folders.write("work/site/deep/b.mjs", "export {}");
    folders.write("work/site/data.json", SECRET);
    folders.write("work/site/other.html", SECRET);
    folders.write("work/other/c.png", png());
    folders.link("work/site/out.css", "secret.css");
    folders.link("work/site/shown.css", "work/site/.hidden/a.css");
    folders.link("work/site/up", "work/other");
    let page = folders.opened("work/site/page.html", "<p>page");

    for given in [
        "0/site/page.html",
        "0/site/a%20b.png",
        "0/site/deep/b.mjs?v=1",
    ] {
        assert!(page.gives(given), "{given}");
    }
    for refused in [
        "",
        "0",
        "0/",
        "0/site",
        "0/site/",
        "0/site/data.json",
        "0/site/other.html",
        "0/site/out.css",
        "0/site/shown.css",
        "0/site/.hidden/a.css",
        "0/site/%2ehidden/a.css",
        "0/site/up/c.png",
        "0/other/c.png",
        "0/.env",
        "0/../secret.txt",
        "0/site/../../../secret.css",
        "0/%2e%2e/%2e%2e/secret.css",
        "0/site%2F..%2F..%2F..%2Fsecret.css",
        "%2Fetc%2Fhosts",
        "0/%2Fetc%2Fhosts",
        "0//etc/hosts",
        "0/site//page.html",
        "0/site/page.html%00.png",
        "0/%FF.png",
        "1/site/page.html",
        "-1/site/page.html",
    ] {
        assert!(!page.gives(refused), "{refused}");
    }
}

#[test]
fn a_page_outside_the_folder_of_the_thread_gets_only_what_it_names() {
    let folders = Folders::new();
    folders.write("away/named.png", png());
    folders.write("away/other.png", png());
    folders.write("away/more/inner.png", png());
    folders.write("away/more/a.css", "p { background: url(inner.png) }");
    folders.write("work/shared.png", png());
    folders.write("work/private.png", png());
    let shared = folders.0.file("work/shared.png");
    let html = format!(
        r#"<img src="named.png"><link rel=stylesheet href="more/a.css"><img src="file://{}">"#,
        shared.display()
    );
    let page = folders.opened("away/page.html", &html);

    for given in [
        "0/page.html",
        "0/named.png",
        "0/more/a.css",
        "0/more/inner.png",
        "1/shared.png",
    ] {
        assert!(page.gives(given), "{given}");
    }
    for refused in ["0/other.png", "1/private.png", "1/.env", "1/../secret.css"] {
        assert!(!page.gives(refused), "{refused}");
    }
    assert!(page.html.contains(&format!("{}1/shared.png", page.prefix)));
}

#[test]
fn a_closed_key_and_a_foreign_one_give_nothing() {
    let folders = Folders::new();
    let page = folders.opened("work/site/page.html", "<p>");
    assert!(page.gives("0/site/page.html"));
    let key = page.prefix.trim_start_matches(FRONT).trim_end_matches('/');
    assert!(page.shelf.has_page(&format!("{key}/0/site/page.html")));

    assert_eq!(page.shelf.answer_site(key).status, 404);
    page.shelf.close(key);

    let answer = page.shelf.answer(&format!("{key}/0/site/page.html"));
    assert_eq!(answer.status, 404);
    let policy = header(&answer, "Content-Security-Policy").expect("a policy");
    assert!(policy.starts_with("default-src 'none'") && !policy.contains(FRONT));
    assert!(!page.shelf.has_page(key));
}

#[test]
fn a_closed_page_gives_nothing_to_a_request_that_was_under_way() {
    let folders = Folders::new();
    folders.write("work/site/page.html", "<p>");
    folders.write("work/site/a.css", "a { background: url(a.png) }");
    let asked = Asked {
        source: folders.0.file("work/site/page.html"),
        folder: folders.0.file("work"),
        copy: None,
    };
    let place = Shelf::with_addresses(FRONT).place();
    let read = read(&asked, place, &AtomicBool::new(false));
    let live = read.expect("a page").live;
    assert!(live.file("0/site/a.css").is_some());
    live.close();
    assert!(live.file("0/site/a.css").is_none());
}
