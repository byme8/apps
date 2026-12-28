use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use tiny_http::Server;

use super::{PAGES, PICTURES};
use crate::pages::Served;
use crate::pages::serve::Answer;

const DIST: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/web/dist");

fn kind(path: &Path) -> &'static str {
    match path.extension().and_then(|ending| ending.to_str()) {
        Some("html") => "text/html; charset=utf-8",
        Some("js") => "text/javascript",
        Some("css") => "text/css",
        Some("woff2") => "font/woff2",
        Some("svg") => "image/svg+xml",
        _ => "application/octet-stream",
    }
}

fn file_of(url: &str) -> Option<PathBuf> {
    let path = url.split('?').next().unwrap_or_default();
    let name = if path == "/" {
        "index.html"
    } else {
        path.strip_prefix('/')?
    };
    let is_plain = name
        .split('/')
        .all(|part| !part.is_empty() && !part.starts_with('.'));
    is_plain.then(|| Path::new(DIST).join(name))
}

fn answer(url: &str, served: &Served, policy: &str) -> Answer {
    if let Some(key) = url.strip_prefix(PAGES) {
        return served.shelf.answer(key);
    }
    if let Some(picture) = url.strip_prefix(PICTURES) {
        let (path, query) = picture.split_once('?').unzip();
        return served.pictures.answer(path.unwrap_or(picture), query);
    }
    let found = file_of(url).and_then(|file| Some((kind(&file), fs::read(file).ok()?)));
    let (status, kind, body) = found.map_or((404, "text/plain", Vec::new()), |(kind, body)| {
        (200, kind, body)
    });
    Answer {
        status,
        headers: vec![
            ("Content-Type", kind.into()),
            ("Content-Security-Policy", policy.into()),
            ("Cache-Control", "no-store".into()),
            ("Referrer-Policy", "no-referrer".into()),
        ],
        body,
    }
}

pub fn is_asked_of(request: &tiny_http::Request, host: &str) -> bool {
    let mut headers = request.headers().iter();
    headers.any(|header| header.field.equiv("Host") && header.value.as_str() == host)
}

fn written(answer: Answer) -> Vec<u8> {
    let Answer {
        status,
        headers,
        body,
    } = answer;
    let length = body.len();
    let mut written = format!("HTTP/1.1 {status} \r\nConnection: close\r\n");
    written += &format!("Content-Length: {length}\r\n");
    for (name, value) in headers {
        written += &format!("{name}: {value}\r\n");
    }
    written += "\r\n";
    let mut written = written.into_bytes();
    written.extend(body);
    written
}

pub fn respond(request: tiny_http::Request, answer: Answer) {
    let mut to = request.into_writer();
    let _ = to.write_all(&written(answer)).and_then(|()| to.flush());
}

pub fn serve(server: &Server, served: &Served, policy: &str, host: &str) {
    for request in server.incoming_requests() {
        if !is_asked_of(&request, host) {
            let _ = request.respond(tiny_http::Response::empty(403));
            continue;
        }
        let answer = answer(request.url(), served, policy);
        respond(request, answer);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pages::pictures::Pictures;
    use crate::pages::serve::Shelf;

    #[test]
    fn only_files_of_the_built_app_are_served() {
        for url in ["//etc/hosts", "/../build.rs", "/assets//etc/hosts", "", "*"] {
            assert_eq!(file_of(url), None, "{url}");
        }
        let index = Some(Path::new(DIST).join("index.html"));
        assert_eq!(file_of("/?link=ws://127.0.0.1:1/token"), index);
        assert_eq!(file_of("/index.html"), index);
    }

    #[test]
    fn a_page_is_not_told_the_address_that_holds_the_token() {
        let served = Served {
            shelf: Shelf::with_addresses(PAGES),
            pictures: Pictures::in_data(PICTURES, Path::new("")),
        };
        let headers = answer("/", &served, "").headers;
        assert!(headers.contains(&("Referrer-Policy", "no-referrer".to_string())));
    }

    #[test]
    fn no_connection_is_kept_for_another_request() {
        let written = written(Answer {
            status: 200,
            headers: vec![("Content-Type", "text/css".into())],
            body: b"p {}".to_vec(),
        });
        let wanted = "HTTP/1.1 200 \r\nConnection: close\r\nContent-Length: 4\r\n\
            Content-Type: text/css\r\n\r\np {}";
        assert_eq!(String::from_utf8(written), Ok(wanted.to_string()));
    }
}
