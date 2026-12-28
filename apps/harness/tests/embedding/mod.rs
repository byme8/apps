#![allow(dead_code)]

use std::io::{ErrorKind, Read, Write};
use std::net::{TcpListener, TcpStream, UdpSocket};
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

use super::hidden::App;

const FOLLOW: &str = "(() => {
    const core = window.__TAURI_INTERNALS__;
    window.said = [];
    window.views = [];
    window.titles = [];
    window.intend = (intent) => { core.invoke('intend', { intent }); };
    addEventListener('message', ({ data }) => said.push(data));
    const heard = ({ message }) => {
        const changes = message?.changes ?? [];
        const large = changes.filter(({ kind }) => kind === 'large').map(({ large }) => large);
        views.push(...large);
        titles.push(...large.map((large) => large?.title));
        window.thread = changes.find(({ kind }) => kind === 'picture')?.scope?.thread ?? window.thread ?? 1;
    };
    core.invoke('subscribe', { changes: `__CHANNEL__:${core.transformCallback(heard)}` });
})()";
const SHOWN: &str = "views.at(-1)?.view";

pub struct Door(TcpListener, UdpSocket);

fn both_on_one_port() -> (TcpListener, UdpSocket) {
    let pairs = std::iter::repeat_with(|| {
        let door = TcpListener::bind("127.0.0.1:0").expect("a port");
        let packets = UdpSocket::bind(door.local_addr().expect("its address")).ok()?;
        Some((door, packets))
    });
    let free = pairs.take(20).flatten().next();
    free.expect("a port that is free for packets too")
}

impl Door {
    pub fn new() -> Self {
        let (door, packets) = both_on_one_port();
        packets
            .set_nonblocking(true)
            .expect("packets that are never waited for");
        let own = Self(door, packets);
        TcpStream::connect(own.address()).expect("the door is open");
        own.0.accept().expect("and tells who came");
        own.0
            .set_nonblocking(true)
            .expect("a door that never waits");
        own
    }

    pub fn address(&self) -> String {
        self.0.local_addr().expect("its address").to_string()
    }

    pub fn port(&self) -> u16 {
        self.0.local_addr().expect("its address").port()
    }

    pub fn who(&self) -> std::io::Result<String> {
        self.0.accept().map(|(mut stream, _)| {
            let mut start = [0; 512];
            let _ = stream.set_read_timeout(Some(Duration::from_secs(1)));
            let count = stream.read(&mut start).unwrap_or(0);
            String::from_utf8_lossy(&start[..count]).into_owned()
        })
    }

    pub fn is_unused(&self) {
        let nobody = self.who();
        assert_eq!(
            nobody.expect_err("nobody came").kind(),
            ErrorKind::WouldBlock
        );
        let packet = self.1.recv(&mut [0; 512]);
        assert_eq!(
            packet.expect_err("no packet came").kind(),
            ErrorKind::WouldBlock
        );
    }
}

pub struct SmallSite {
    pub port: u16,
    pub asked: Receiver<String>,
}

impl SmallSite {
    pub fn new(host: &str, html: &str) -> Self {
        let door = TcpListener::bind((host, 0)).expect("a port");
        let port = door.local_addr().expect("its address").port();
        let (tell, asked) = mpsc::channel();
        let answer = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\n\
             Connection: close\r\nSet-Cookie: login=yes\r\n\r\n{html}",
            html.len()
        );
        std::thread::spawn(move || {
            for mut stream in door.incoming().flatten() {
                let mut bytes = [0; 4096];
                let count = stream.read(&mut bytes).unwrap_or(0);
                let _ = stream.write_all(answer.as_bytes());
                let _ = tell.send(String::from_utf8_lossy(&bytes[..count]).into_owned());
            }
        });
        Self { port, asked }
    }

    pub fn is_asked_for(&self, start: &str) -> String {
        loop {
            let limit = Duration::from_secs(20);
            let asked = self.asked.recv_timeout(limit).expect("a request");
            if asked.starts_with(start) {
                return asked;
            }
        }
    }
}

pub fn follow(app: &mut App) {
    app.eval(FOLLOW);
    app.until("views.length > 0");
}

pub fn project(app: &App) -> PathBuf {
    let page = app.page_file();
    page.parent().expect("the project").to_path_buf()
}

pub fn text(app: &mut App, script: &str) -> String {
    app.eval(script).replace("\\/", "/")
}

fn opened(app: &mut App, intent: &str, kind: &str) -> String {
    app.eval(&format!("views.length = 0, intend({intent})"));
    app.until(&format!("{SHOWN}?.kind === '{kind}'"));
    text(app, &format!("{SHOWN}.address"))
}

pub fn open_file(app: &mut App, name: &str) -> String {
    let intent = format!("{{ kind: 'openFile', thread, path: '{name}' }}");
    opened(app, &intent, "document")
}

pub fn open_site(app: &mut App, url: &str) -> String {
    let intent = format!("{{ kind: 'openLink', url: '{url}' }}");
    opened(app, &intent, "site")
}

pub fn frame(app: &mut App, address: &str, sandbox: &str) {
    app.eval(&format!(
        "document.body.append(Object.assign(document.createElement('iframe'), {{
            sandbox: '{sandbox}', src: '{address}',
        }}))"
    ));
}

pub const OF_PAGE: &str = "allow-scripts allow-forms";
pub const OF_SITE: &str = "allow-scripts allow-forms allow-same-origin";
