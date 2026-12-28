use std::time::Duration;

use tauri::{Builder, Url, Wry, http};

use super::PAGES;
use super::helpers::Helpers;
use super::kept::AreKept;
use crate::pages::serve::{Answer, Shelf};
use crate::pages::site::is_local;
use crate::pages::{Served, policy};

const PAGE: &str = "page";
const PICTURE: &str = "picture";
const SITE: &str = "site";
const SITES: &str = "site://localhost/";
const HOST: &str = "localhost";
const LONGEST_WAIT: Duration = Duration::from_secs(10);
const APP_SCHEME: &str = "tauri";

fn path_in(path: &str) -> &str {
    path.strip_prefix('/').unwrap_or(path)
}

fn may_lead_inside_a_site(url: &Url, shelf: &Shelf) -> bool {
    let sites = shelf.open_sites();
    match url.scheme() {
        "http" => !sites.is_empty() && is_local(url),
        "https" => sites.iter().any(|site| !site.is_numbered_six()),
        "about" | "blob" => !sites.is_empty(),
        _ => false,
    }
}

pub fn may_lead_to(url: &Url, shelf: &Shelf) -> bool {
    let is_ours = url.host_str() == Some(HOST);
    match url.scheme() {
        APP_SCHEME => is_ours,
        PAGE => is_ours && shelf.has_page(path_in(url.path())),
        SITE => is_ours && shelf.has_site(path_in(url.path())),
        _ => may_lead_inside_a_site(url, shelf),
    }
}

fn response(answer: Answer) -> http::Response<Vec<u8>> {
    let Answer {
        status,
        headers,
        body,
    } = answer;
    let mut response = http::Response::builder().status(status);
    for (name, value) in headers {
        response = response.header(name, value);
    }
    response.body(body).unwrap_or_default()
}

pub fn policy() -> String {
    policy::of_ui("ipc: http://ipc.localhost", "page: site:", "picture:")
}

fn shelf_for(pages: Shelf, may_serve: &AreKept, longest: Duration) -> Shelf {
    if may_serve.wait(longest) {
        pages
    } else {
        Shelf::with_addresses(PAGES)
    }
}

pub fn register(builder: Builder<Wry>, served: &Served, may_serve: AreKept) -> Builder<Wry> {
    let Served { shelf, pictures } = served.clone();
    let sites = shelf.clone();
    sites.show_sites_at(SITES);
    let for_pages = Helpers::start("harness-serve");
    let for_pictures = Helpers::start("harness-picture");
    builder
        .register_asynchronous_uri_scheme_protocol(PAGE, move |_, request, responder| {
            let (pages, may_serve) = (shelf.clone(), may_serve.clone());
            for_pages.give(move || {
                let shelf = shelf_for(pages, &may_serve, LONGEST_WAIT);
                responder.respond(response(shelf.answer(path_in(request.uri().path()))));
            });
        })
        .register_uri_scheme_protocol(SITE, move |_, request| {
            response(sites.answer_site(path_in(request.uri().path())))
        })
        .register_asynchronous_uri_scheme_protocol(PICTURE, move |_, request, responder| {
            let pictures = pictures.clone();
            for_pictures.give(move || {
                let uri = request.uri();
                let answer = pictures.answer(path_in(uri.path()), uri.query());
                responder.respond(response(answer));
            });
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pages::site::Site;

    fn leads(shelf: &Shelf, address: &str) -> bool {
        may_lead_to(&Url::parse(address).expect("an address"), shelf)
    }

    fn opened(shelf: &Shelf, address: &str) -> (String, String) {
        let site = Site::of(&Url::parse(address).expect("an address"));
        shelf
            .open_site(site.expect("a local site"))
            .expect("a wrapper")
    }

    #[test]
    fn a_page_without_its_rules_ends_in_an_error() {
        let shelf = Shelf::with_addresses(PAGES);
        let file = std::env::temp_dir().join(format!("harness-rules-{}.html", std::process::id()));
        std::fs::write(&file, "a page").expect("a page");
        let address = shelf.address_of(&file).expect("its address");
        let key = address.strip_prefix(PAGES).expect("ours");
        let may_serve = AreKept::default();
        let status = || {
            let shelf = shelf_for(shelf.clone(), &may_serve, Duration::from_millis(20));
            shelf.answer(key).status
        };
        assert_eq!(status(), 404);
        may_serve.set(true);
        assert_eq!(status(), 200);
        std::fs::remove_file(file).expect("no page is left");
    }

    #[test]
    fn the_ui_frames_pages_and_wrappers_and_no_site() {
        let policy = policy();
        let mut parts = policy.split("; ");
        assert!(parts.any(|part| part == "frame-src page: site:"));
        assert!(policy.ends_with("frame-ancestors 'none'"));
        assert!(!policy.contains("127.0.0.1") && !policy.contains("//localhost"));
    }

    #[test]
    fn a_frame_goes_to_a_local_address_only_while_a_site_is_open() {
        let shelf = Shelf::with_addresses(PAGES);
        shelf.show_sites_at(SITES);
        let inside = [
            "http://localhost:3000/",
            "http://127.0.0.1:1/",
            "https://example.com/",
            "about:blank",
            "blob:http://localhost:3000/1",
        ];
        assert!(inside.iter().all(|address| !leads(&shelf, address)));

        let (key, wrapper) = opened(&shelf, "http://localhost:3000/");
        assert!(leads(&shelf, &wrapper));
        assert!(inside.iter().all(|address| leads(&shelf, address)));
        for other in [
            "http://example.com/",
            "file:///etc/hosts",
            "data:text/html,",
        ] {
            assert!(!leads(&shelf, other), "{other}");
        }
        assert!(!leads(&shelf, &wrapper.replace("site:", "page:")));
        assert!(!leads(&shelf, "site://localhost/0"));

        shelf.close(&key);
        assert!(!leads(&shelf, &wrapper));
        assert!(inside.iter().all(|address| !leads(&shelf, address)));
    }

    #[test]
    fn a_site_that_no_policy_can_hold_leads_to_no_other_host() {
        let shelf = Shelf::with_addresses(PAGES);
        shelf.show_sites_at(SITES);
        opened(&shelf, "http://[::1]:3000/");
        assert!(leads(&shelf, "http://[::1]:3000/more"));
        assert!(!leads(&shelf, "https://example.com/"));
        assert!(!leads(&shelf, "http://example.com/"));
    }
}
