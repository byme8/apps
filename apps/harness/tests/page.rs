#![cfg(target_os = "macos")]

mod embedding;
mod hidden;

use std::fs;
use std::time::Duration;

use embedding::{Door, OF_PAGE, SmallSite, follow, frame, open_file, open_site, project, text};
use hidden::App;

const A_WHILE: Duration = Duration::from_secs(1);
const FONT: &str = "/System/Library/Fonts/Supplemental/Arial.ttf";
const LISTEN: &str = "window.said = [], addEventListener('message', ({ data }) => said.push(data))";
const FOCUS_THE_PAGE: &str = "document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Tab' })), document.querySelector('iframe').focus()";

const HOSTILE: &str = include_str!("embedding/hostile.js");
const WAYS: [&str; 42] = [
    "preconnect",
    "prefetch",
    "style",
    "fetch",
    "xhr",
    "beacon",
    "socket",
    "events",
    "picture",
    "video",
    "script",
    "frame",
    "object",
    "embed",
    "worker",
    "form",
    "ping",
    "link",
    "drawnLink",
    "aside",
    "loose",
    "shade",
    "area",
    "drawnAside",
    "formAside",
    "anew",
    "leave",
    "refresh",
    "parent",
    "top",
    "open",
    "peer",
    "nested",
    "nestedScript",
    "nestedAsks",
    "transport",
    "call",
    "carrier",
    "reads",
    "wrapper",
    "drawing",
    "policy",
];
const PAGE: &str = "<!doctype html><body><script src=hostile.js></script>";
const FORGER: &str = "<input id=field><script>
    const held = { ctrl: false, meta: false, shift: false, alt: false };
    const told = [
        { kind: 'pressed' },
        { kind: 'offer', text: 'forged' },
        { kind: 'link', url: 'https://example.com/forged' },
        { kind: 'key', key: 'n', code: 'KeyN', ...held, meta: true },
        { kind: 'key', key: 'q', code: 'KeyQ', ...held, meta: true },
        { kind: 'key', key: 'Enter', code: 'Enter', ...held },
    ];
    setInterval(() => {
        window.focus();
        field.focus();
        harness.offer('forged');
        told.forEach((harness) => parent.postMessage({ harness }, '*'));
    }, 100);
    </script>";
const DRAWING: &str = include_str!("embedding/leaves.svg");

fn tries_every_way(app: &mut App, address: &str, door: &Door) {
    let folder = address
        .rsplit_once('/')
        .map_or(address, |(folder, _)| folder);
    app.eval("said.length = 0");
    for way in WAYS {
        let hash = format!("{way}|{}|{folder}/", door.address());
        frame(app, &format!("{address}#{hash}"), OF_PAGE);
        app.until(&format!("said.includes('{way}')"));
    }
    std::thread::sleep(A_WHILE * 2);
    door.is_unused();
    assert_eq!(
        app.eval("said.filter((one) => /worked|^referrer ./.test(one)).join()"),
        ""
    );
    assert_eq!(app.eval("views.at(-1)?.title === 'example.com'"), "false");
    assert_eq!(app.hear("open outside", A_WHILE), None);
}

#[test]
fn no_way_leads_out_of_a_page_that_was_opened_large() {
    let door = Door::new();
    let mut app = App::start();
    let project = project(&app);
    for (name, text) in [
        ("page.html", PAGE),
        ("hostile.js", HOSTILE),
        ("leaves.svg", DRAWING),
    ] {
        fs::write(project.join(name), text).expect("a file of the test's own");
    }
    follow(&mut app);
    let address = open_file(&mut app, "page.html");
    tries_every_way(&mut app, &address, &door);
    assert_eq!(app.eval("said.includes('drawn')"), "true");
    assert_eq!(text(&mut app, "location.href"), "tauri://localhost/");
}

#[test]
fn no_way_leads_out_of_a_page_in_a_reply_while_a_site_is_open() {
    let door = Door::new();
    let site = SmallSite::new("127.0.0.1", "<p>site");
    let mut app = App::start();
    fs::write(project(&app).join("hostile.js"), HOSTILE).expect("a file of the test's own");
    app.show_page(PAGE);
    let address = text(
        &mut app,
        "document.querySelector('iframe').src.split('#')[0]",
    );
    follow(&mut app);
    open_site(&mut app, &format!("http://localhost:{}/", site.port));
    tries_every_way(&mut app, &address, &door);
}

#[test]
fn a_page_opened_large_uses_the_files_beside_it_and_cannot_read_them() {
    let mut app = App::start();
    let project = project(&app);
    let files: [(&str, &[u8]); 6] = [
        (
            "a.svg",
            b"<svg xmlns='http://www.w3.org/2000/svg' width='7' height='7'/>",
        ),
        (
            "a.css",
            b"@import 'b.css'; @font-face { font-family: own; src: url(a.ttf) }",
        ),
        ("b.css", b"#p { width: 123px }"),
        (
            "a.mjs",
            b"import { b } from './b.mjs'; tell('module ' + b);",
        ),
        ("b.mjs", b"export const b = 7;"),
        ("page.html", include_bytes!("embedding/beside.html")),
    ];
    for (name, bytes) in files {
        fs::write(project.join(name), bytes).expect("a file of the test's own");
    }
    fs::copy(FONT, project.join("a.ttf")).expect("a font");
    follow(&mut app);
    let address = open_file(&mut app, "page.html");
    frame(&mut app, &address, OF_PAGE);
    app.until("said.includes('done')");

    for said in [
        "module 7",
        "picture 7",
        "width 123px",
        "font own",
        "origin null",
        "fetch refused",
        "canvas refused",
        "rules refused",
        "storage refused",
    ] {
        assert_eq!(
            app.eval(&format!("said.includes('{said}')")),
            "true",
            "{said}"
        );
    }
}

#[test]
fn a_page_that_forges_what_the_user_did_is_not_heard() {
    let mut app = App::start();
    app.show_page(FORGER);
    app.eval(LISTEN);
    app.until("said.length > 60");
    app.eval("document.querySelector('[aria-label=Message]').focus()");
    std::thread::sleep(A_WHILE * 2);

    assert_eq!(app.hear("open outside", A_WHILE), None);
    assert_eq!(app.hear("quit", A_WHILE), None);
    let field = "document.querySelector('[aria-label=Message]')";
    assert_eq!(app.eval(&format!("{field}.value")), "");
    assert_eq!(
        app.eval(&format!("document.activeElement === {field}")),
        "true"
    );
    assert_eq!(
        app.eval("document.querySelectorAll('[data-row^=\"t:\"]').length"),
        "1"
    );
}

#[test]
fn cmd_q_and_cmd_w_in_a_page_do_nothing() {
    let mut app = App::start();
    app.eval(LISTEN);
    app.show_page(
        "<script>
        addEventListener('keydown', ({ key }) => parent.postMessage(key, '*'));
        addEventListener('load', () => parent.postMessage('ready', '*'));
        </script>",
    );
    app.until("said.includes('ready')");
    app.eval(FOCUS_THE_PAGE);
    app.order("key a");
    app.until("said.includes('a')");

    for keys in ["key cmd+q", "key cmd+w"] {
        app.order(keys);
        assert_eq!(app.hear("quit", A_WHILE), None, "{keys}");
    }
    assert_eq!(app.eval("document.activeElement.tagName"), "IFRAME");
    assert_eq!(
        app.eval("said.includes('q') || said.includes('w')"),
        "false"
    );
}
