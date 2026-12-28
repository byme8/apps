use std::net::Ipv4Addr;

use tiny_http::{Response, Server};

use super::http::{is_asked_of, respond};
use crate::desk::aside;
use crate::pages::serve::Shelf;

pub fn serve(shelf: &Shelf) -> Option<String> {
    let server = Server::http((Ipv4Addr::LOCALHOST, 0)).ok()?;
    let host = format!("127.0.0.1:{}", server.server_addr().to_ip()?.port());
    let front = format!("http://{host}/");
    shelf.show_sites_at(&front);
    let shelf = shelf.clone();
    aside("harness-sites", move || {
        for request in server.incoming_requests() {
            if is_asked_of(&request, &host) {
                let key = request.url().strip_prefix('/').unwrap_or_default();
                let answer = shelf.answer_site(key);
                respond(request, answer);
            } else {
                let _ = request.respond(Response::empty(403));
            }
        }
    });
    Some(front)
}
