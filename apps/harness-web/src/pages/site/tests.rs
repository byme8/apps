use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

use tauri::Url;

use super::Site;
use super::check::{Checked, check};

struct Small {
    port: u16,
    asked: Receiver<String>,
}

impl Small {
    fn at(host: &str, answer: impl Fn(&str) -> String + Send + 'static) -> Self {
        let door = TcpListener::bind((host, 0)).expect("a port");
        let port = door.local_addr().expect("its address").port();
        let (tell, asked) = mpsc::channel();
        std::thread::spawn(move || {
            for mut stream in door.incoming().flatten() {
                let request = heard(&mut stream);
                let _ = stream.write_all(answer(&request).as_bytes());
                if tell.send(request).is_err() {
                    return;
                }
            }
        });
        Self { port, asked }
    }

    fn with(headers: &'static str) -> Self {
        Self::at("127.0.0.1", move |_| {
            format!("HTTP/1.1 200 OK\r\n{headers}Content-Length: 0\r\n\r\n")
        })
    }

    fn name(&self) -> String {
        format!("localhost:{}", self.port)
    }

    fn check(&self) -> Checked {
        checked(&format!("http://{}/a?b#c", self.name()))
    }
}

fn heard(stream: &mut TcpStream) -> String {
    let mut bytes = Vec::new();
    let mut part = [0; 1024];
    while !bytes.ends_with(b"\r\n\r\n") {
        match stream.read(&mut part) {
            Ok(count) if count > 0 => bytes.extend_from_slice(&part[..count]),
            _ => break,
        }
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

fn checked(url: &str) -> Checked {
    let url = Url::parse(url).expect("an address");
    check(&Site::of(&url).expect("a local site"))
}

fn redirect(to: &str) -> String {
    format!("HTTP/1.1 302 Found\r\nLocation: {to}\r\nContent-Length: 0\r\n\r\n")
}

#[test]
fn a_site_that_forbids_to_be_embedded_is_refused() {
    for headers in [
        "X-Frame-Options: DENY\r\n",
        "x-frame-options: SameOrigin\r\n",
        "X-Frame-Options: ALLOWALL, DENY\r\n",
        "X-Frame-Options: ALLOWALL\r\nX-Frame-Options: SAMEORIGIN\r\n",
        "Content-Security-Policy: default-src *; Frame-Ancestors 'none'\r\n",
        "Content-Security-Policy: default-src *, frame-ancestors *\r\n",
        "Content-Security-Policy: default-src *\r\nContent-Security-Policy: frame-ancestors 'self'\r\n",
        "X-Frame-Options: DENY\r\nContent-Security-Policy: frame-ancestors *\r\n",
    ] {
        let site = Small::with(headers);
        let why = format!("{} does not allow itself to be shown here", site.name());
        assert_eq!(site.check(), Checked::Refused(why), "{headers}");
    }
}

#[test]
fn a_site_without_a_word_on_it_is_shown() {
    for headers in [
        "",
        "X-Frame-Options: ALLOWALL\r\n",
        "X-Frame-Options: ALLOW-FROM http://example.com\r\n",
        "Content-Security-Policy: default-src 'self'; frame-src x\r\n",
        "Content-Security-Policy-Report-Only: frame-ancestors 'none'\r\n",
    ] {
        assert_eq!(Small::with(headers).check(), Checked::Shown, "{headers}");
    }
}

#[test]
fn a_site_is_asked_as_a_frame_asks_and_an_error_of_its_own_is_shown() {
    let site = Small::at("127.0.0.1", |_| {
        "HTTP/1.1 500 Broken\r\nContent-Length: 9\r\n\r\n".into()
    });
    assert_eq!(site.check(), Checked::Shown);

    let asked = site.asked.recv().expect("a request").to_ascii_lowercase();
    assert!(asked.starts_with("get /a?b http/1.1\r\n"), "{asked}");
    assert!(asked.contains("accept: text/html\r\n"));
    assert!(asked.contains("sec-fetch-dest: iframe\r\n"));
}

#[test]
fn a_site_is_found_under_each_of_its_names() {
    let four = Small::with("");
    assert_eq!(
        checked(&format!("http://127.0.0.1:{}/", four.port)),
        Checked::Shown
    );
    let six = Small::at("::1", |_| {
        "HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n".into()
    });
    assert_eq!(
        checked(&format!("http://[::1]:{}/", six.port)),
        Checked::Shown
    );
    assert_eq!(six.check(), Checked::Shown);
}

#[test]
fn nobody_or_nonsense_is_no_answer() {
    let door = TcpListener::bind("127.0.0.1:0").expect("a port");
    let port = door.local_addr().expect("its address").port();
    drop(door);
    let why = Checked::Refused(format!("localhost:{port} does not answer"));
    let start = Instant::now();
    assert_eq!(checked(&format!("http://localhost:{port}/")), why);
    assert!(start.elapsed() < Duration::from_secs(5));

    let odd = Small::at("127.0.0.1", |_| "hello".into());
    assert_eq!(
        odd.check(),
        Checked::Refused(format!("{} does not answer", odd.name()))
    );
}

#[test]
fn a_site_is_followed_to_local_sites_and_no_further() {
    let last = Small::with("X-Frame-Options: DENY\r\n");
    let to = format!("http://127.0.0.1:{}/login", last.port);
    let first = Small::at("127.0.0.1", move |_| redirect(&to));
    let forbids = format!("{} does not allow itself to be shown here", first.name());
    assert_eq!(first.check(), Checked::Refused(forbids));
    assert!(
        last.asked
            .recv()
            .expect("a request")
            .starts_with("GET /login")
    );

    let relative = Small::at("127.0.0.1", |asked| {
        if asked.starts_with("GET /b ") {
            "HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n".into()
        } else {
            redirect("/b")
        }
    });
    assert_eq!(relative.check(), Checked::Shown);

    let circle = Small::at("127.0.0.1", |_| redirect("/a"));
    assert_eq!(
        circle.check(),
        Checked::Refused(format!("{} does not answer", circle.name()))
    );
}

#[test]
fn a_site_that_leads_away_is_refused_before_anybody_there_is_asked() {
    let other = TcpListener::bind("127.0.0.1:0").expect("a port");
    let port = other.local_addr().expect("its address").port();
    for (to, named) in [
        (
            format!("http://localhost.example:{port}/"),
            format!("localhost.example:{port}"),
        ),
        (
            format!("http://127.0.0.2:{port}/"),
            format!("127.0.0.2:{port}"),
        ),
        (
            format!("https://localhost:{port}/"),
            format!("localhost:{port}"),
        ),
        ("//example.com/x".into(), "example.com".into()),
    ] {
        let site = Small::at("127.0.0.1", move |_| redirect(&to));
        let why = format!(
            "{} leads to {named}, which is not a local site",
            site.name()
        );
        assert_eq!(site.check(), Checked::Refused(why));
    }
    other
        .set_nonblocking(true)
        .expect("a door that never waits");
    assert!(other.accept().is_err());
}

fn site(url: &str) -> Option<String> {
    let site = Url::parse(url).ok().and_then(|url| Site::of(&url));
    site.map(|site| site.url().to_string())
}

#[test]
fn only_an_address_of_this_machine_is_a_local_site() {
    for (given, plain) in [
        ("http://localhost:3000", "http://localhost:3000/"),
        ("http://LOCALHOST/a?b#c", "http://localhost/a?b#c"),
        ("http://127.0.0.1:80/", "http://127.0.0.1/"),
        ("http://127.1:5173/", "http://127.0.0.1:5173/"),
        ("http://[::1]:3000/", "http://[::1]:3000/"),
        ("http://[0:0:0:0:0:0:0:1]/", "http://[::1]/"),
    ] {
        assert_eq!(site(given).as_deref(), Some(plain), "{given}");
    }
    for other in [
        "https://localhost:3000/",
        "http://localhost.example.com/",
        "http://localhost@example.com/",
        "http://me@localhost/",
        "http://me:secret@localhost/",
        "http://127.0.0.2/",
        "http://0.0.0.0/",
        "http://192.168.0.1/",
        "http://[::2]/",
        "file:///etc/hosts",
        "ws://localhost/",
    ] {
        assert_eq!(site(other), None, "{other}");
    }
}
