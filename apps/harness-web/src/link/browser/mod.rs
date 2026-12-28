#[cfg(not(debug_assertions))]
compile_error!("the feature `browser` is for development and must not be in a release build");

mod door;
mod drags;
mod host;
mod http;
mod sites;
mod socket;

use std::net::{Ipv4Addr, TcpListener};
use std::time::Duration;

use tiny_http::Server;

use crate::args::Args;
use crate::desk::{self, WindowName, aside};
use crate::pages::pictures::Pictures;
use crate::pages::serve::Shelf;
use crate::pages::{Served, policy};
use door::{Door, OpenWindows};
use host::{NoWindow, say};

const PAGES: &str = "/page/";
const PICTURES: &str = "/picture/";
const LONGEST_LEAVE: Duration = Duration::from_secs(40);

pub fn run(args: Args) {
    let server = Server::http((Ipv4Addr::LOCALHOST, 0)).expect("a port for the page");
    let port = server
        .server_addr()
        .to_ip()
        .map_or(0, |address| address.port());
    let sockets = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).expect("a port for the socket");
    let socket_port = sockets.local_addr().map_or(0, |address| address.port());
    let host = format!("127.0.0.1:{port}");
    let origin = format!("http://{host}");
    let link = format!("ws://127.0.0.1:{socket_port}");
    let served = Served {
        shelf: Shelf::with_addresses(&format!("{origin}{PAGES}")),
        pictures: Pictures::in_data(PICTURES, &args.data),
    };
    let frames = std::iter::once(format!("{origin}{PAGES}")).chain(sites::serve(&served.shelf));
    let policy = policy::of_ui(&link, &frames.collect::<Vec<_>>().join(" "), "");
    let (ends, end) = flume::unbounded();
    let windows = OpenWindows::default();
    let door = Door::new(origin, link, windows.clone());
    say(&door.address_of(WindowName::Main));
    let no_window = NoWindow::new(ends, windows, door.clone());
    let input = no_window.input();
    let desk = desk::open(args, served.clone(), Box::new(no_window));
    input.follow(desk.clone());
    aside("harness-http", move || {
        http::serve(&server, &served, &policy, &host);
    });
    let to_desk = desk.clone();
    aside("harness-sockets", move || {
        for stream in sockets.incoming().flatten() {
            let (door, desk) = (door.clone(), to_desk.clone());
            aside("harness-socket", move || {
                async_io::block_on(socket::talk(stream, door, desk));
            });
        }
    });
    let _ = end.recv();
    desk::leave(&desk, LONGEST_LEAVE);
}
