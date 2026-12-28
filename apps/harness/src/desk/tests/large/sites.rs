use std::io::{Read, Write};
use std::net::TcpListener;

use super::{Room, address};
use crate::desk::large::seen::{Seen, Told};
use crate::link::around::large::View;
use crate::link::intent::Intent;
use crate::pages::site::check::Checked;

const SITES: &str = "site/";

fn site(headers: &'static str) -> String {
    let door = TcpListener::bind("127.0.0.1:0").expect("a port");
    let port = door.local_addr().expect("its address").port();
    std::thread::spawn(move || {
        for mut stream in door.incoming().flatten() {
            let _ = stream.read(&mut [0; 1024]);
            let answer = format!("HTTP/1.1 200 OK\r\n{headers}Content-Length: 0\r\n\r\n");
            let _ = stream.write_all(answer.as_bytes());
        }
    });
    format!("localhost:{port}")
}

fn room() -> Room {
    let room = Room::new();
    room.desk.shelf.show_sites_at(SITES);
    room
}

impl Room {
    fn follows(&mut self, url: &str) {
        self.intend(Intent::OpenLink { url: url.into() });
    }

    fn wrapper(&self, view: &View) -> Option<String> {
        let address = address(view);
        let answer = self.desk.shelf.answer_site(address.strip_prefix(SITES)?);
        (answer.status == 200).then(|| String::from_utf8_lossy(&answer.body).into_owned())
    }
}

#[test]
fn a_local_link_opens_large_and_another_one_outside() {
    let mut room = room();
    for url in ["https://example.com/", "mailto:me@example.com"] {
        room.follows(url);
        assert_eq!(room.hears_host(), [format!("open_outside {url}")]);
    }
    for url in [
        "file:///etc/hosts",
        "javascript:alert(1)",
        "data:,",
        "page.html",
        "",
    ] {
        room.follows(url);
    }
    assert_eq!(room.large(), None);

    let name = site("");
    let url = format!("http://{name}/a");
    room.follows(&url);
    let text = format!("Waiting for {name}");
    assert_eq!(room.view(), View::Waiting { text });
    let view = room.until_looked();
    assert!(matches!(&view, View::Site { url: shown, .. } if *shown == url));
    assert!(room.wrapper(&view).expect("a wrapper").contains(&url));
    assert_eq!(room.large().expect("a large view").title, name);

    let number = room.shown_number();
    room.intend(Intent::OpenSiteOutside { number: number - 1 });
    room.intend(Intent::OpenSiteOutside { number });
    assert_eq!(room.hears_host(), [format!("open_outside {url}")]);
}

#[test]
fn a_reload_asks_again_and_closing_takes_the_wrapper_away() {
    let mut room = room();
    room.follows(&format!("http://{}/", site("")));
    let first = room.until_looked();
    let number = room.shown_number();
    room.intend(Intent::ReloadLarge { number });
    assert!(matches!(room.view(), View::Waiting { .. }));
    assert_eq!(room.wrapper(&first), None);

    let late = Seen {
        round: 0,
        what: Told::Site(Checked::Refused("late".into())),
    };
    room.desk.large_seen(super::MAIN, number, late);
    assert!(matches!(room.view(), View::Waiting { .. }));

    let second = room.until_looked();
    assert_ne!(address(&first), address(&second));
    assert_eq!(room.shown_number(), number);
    room.intend(Intent::CloseLarge { number });
    assert_eq!(room.wrapper(&second), None);
    assert!(room.desk.shelf.open_sites().is_empty());
}

#[test]
fn a_site_that_forbids_it_can_be_opened_outside() {
    let mut room = room();
    let name = site("X-Frame-Options: DENY\r\n");
    let url = format!("http://{name}/");
    room.follows(&url);
    let refused = View::Refused {
        text: format!("{name} does not allow itself to be shown here"),
        url: Some(url.clone()),
    };
    assert_eq!(room.until_looked(), refused);
    assert!(room.desk.shelf.open_sites().is_empty());

    let number = room.shown_number();
    room.intend(Intent::OpenSiteOutside { number });
    assert_eq!(room.hears_host(), [format!("open_outside {url}")]);
}
