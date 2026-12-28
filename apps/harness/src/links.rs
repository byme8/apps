use std::path::{Path, PathBuf};

use tauri::Url;

use crate::desk::aside;
use crate::pages::site::Site;
use crate::process;

const OPENER: &str = "/usr/bin/open";
const SCHEMES: [&str; 3] = ["http", "https", "mailto"];

#[derive(Debug, PartialEq, Eq)]
pub enum Target {
    Site(Site),
    Outside(String),
    Nothing,
}

pub fn target(url: &str) -> Target {
    let Ok(url) = Url::parse(url) else {
        return Target::Nothing;
    };
    match Site::of(&url) {
        Some(site) => Target::Site(site),
        None if SCHEMES.contains(&url.scheme()) => Target::Outside(url.into()),
        None => Target::Nothing,
    }
}

fn may_open(url: &str) -> bool {
    Url::parse(url).is_ok_and(|url| SCHEMES.contains(&url.scheme()))
}

pub fn open(url: String) {
    if !may_open(&url) {
        return;
    }
    aside("harness-link", move || {
        if let Err(e) = process::program(Path::new(OPENER)).arg(url).status() {
            eprintln!("the link could not be opened: {e}");
        }
    });
}

pub fn show_folder(folder: PathBuf) {
    aside("harness-folder", move || {
        if let Err(e) = process::program(Path::new(OPENER)).arg(folder).status() {
            eprintln!("the folder could not be opened: {e}");
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_link_opens_here_outside_or_not_at_all() {
        assert!(matches!(target("http://localhost:3000"), Target::Site(_)));
        for outside in [
            "https://example.com/a?b=1",
            "http://example.com/",
            "mailto:me@example.com",
            "https://localhost:3000/",
        ] {
            assert_eq!(target(outside), Target::Outside(outside.into()));
        }
        for nothing in [
            "",
            "-a",
            "build.html",
            "//example.com/",
            "file:///etc/hosts",
            "javascript:alert(1)",
            " javascript:alert(1)",
            "data:text/html,<p>",
            "tauri://localhost/",
            "x-apple.systempreferences:",
        ] {
            assert_eq!(target(nothing), Target::Nothing, "{nothing}");
        }
    }
}
