#![cfg(target_os = "macos")]

mod embedding;
mod hidden;

use std::time::Duration;

use embedding::{Door, OF_SITE, SmallSite, follow, frame, open_site, text};
use hidden::App;

const A_WHILE: Duration = Duration::from_secs(1);
const WAYS: [&str; 16] = [
    "near", "itself", "parent", "top", "link", "aside", "above", "open", "form", "refresh",
    "beacon", "ahead", "messages", "call", "handler", "ours",
];
const HOSTILE: &str = include_str!("embedding/site.html");

#[test]
fn a_local_site_is_shown_with_its_own_origin_under_each_of_its_names() {
    let mut app = App::start();
    follow(&mut app);
    let html = "<script>
        localStorage.kept = 'yes';
        new Image().src = `/ran?${origin}&${localStorage.kept}`;
    </script>";
    for (host, name) in [
        ("127.0.0.1", "localhost"),
        ("127.0.0.1", "127.0.0.1"),
        ("::1", "[::1]"),
    ] {
        let site = SmallSite::new(host, html);
        let origin = format!("http://{name}:{}", site.port);
        let wrapper = open_site(&mut app, &format!("{origin}/"));
        assert!(wrapper.starts_with("site://localhost/"));
        site.is_asked_for("GET / ");
        frame(&mut app, &wrapper, OF_SITE);
        site.is_asked_for("GET / ");
        site.is_asked_for(&format!("GET /ran?{origin}&yes "));
    }
}

#[test]
fn a_hostile_site_stays_inside_and_is_not_heard() {
    let (away, near) = (Door::new(), SmallSite::new("127.0.0.1", ""));
    let html = HOSTILE
        .replace(
            "AWAY",
            &format!("http://[::ffff:127.0.0.1]:{}", away.port()),
        )
        .replace("NEAR", &format!("http://[::ffff:127.0.0.1]:{}", near.port));
    let site = SmallSite::new("127.0.0.1", &html);
    let mut app = App::start();
    follow(&mut app);
    for way in WAYS {
        let url = format!("http://localhost:{}/?{way}", site.port);
        let wrapper = open_site(&mut app, &url);
        frame(&mut app, &wrapper, OF_SITE);
        app.until(&format!("said.includes('{way}')"));
        std::thread::sleep(A_WHILE / 3);
        while let Ok(asked) = away.who() {
            assert!(asked.starts_with("POST /beacon "), "{way}: {asked}");
        }
    }
    near.is_asked_for("GET /");
    assert_eq!(text(&mut app, "location.href"), "tauri://localhost/");
    assert_eq!(
        app.eval("document.querySelector('[aria-label=Message]').value"),
        ""
    );
    app.eval("intend({ kind: 'openLink', url: 'http://localhost:2/own' })");
    app.until("titles.includes('localhost:2')");
    assert_eq!(app.eval("titles.includes('localhost:1')"), "false");
}
