use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use super::open::live::{Live, Served};
use super::policy;
use super::site::{Site, wrapper};

const KEY_BYTES: usize = 16;
const HTML: &str = "text/html; charset=utf-8";
const SCRIPT: &str = include_str!(concat!(env!("OUT_DIR"), "/page.js"));
const STYLE: &str = include_str!("script/page.css");
const DOCTYPE: &str = "<!doctype";

#[derive(Clone)]
enum Shown {
    Kept(PathBuf),
    Live(Arc<Live>),
    Site(Site),
}

#[derive(Default)]
struct Known {
    keys: HashMap<PathBuf, String>,
    shown: HashMap<String, Shown>,
}

#[derive(Clone)]
pub struct Shelf {
    known: Arc<Mutex<Known>>,
    front: Arc<str>,
    sites: Arc<OnceLock<String>>,
}

#[derive(Clone)]
pub struct Place {
    pub key: String,
    pub prefix: String,
}

pub struct Answer {
    pub status: u16,
    pub headers: Vec<(&'static str, String)>,
    pub body: Vec<u8>,
}

pub fn random_key() -> String {
    let mut bytes = [0; KEY_BYTES];
    getrandom::fill(&mut bytes).expect("the system gives random bytes");
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

impl Shelf {
    pub fn with_addresses(front: &str) -> Self {
        Self {
            known: Arc::default(),
            front: front.into(),
            sites: Arc::default(),
        }
    }

    pub fn show_sites_at(&self, front: &str) {
        let _ = self.sites.set(front.to_string());
    }

    fn with<T>(&self, act: impl FnOnce(&mut Known) -> T) -> T {
        act(&mut self.known.lock().unwrap_or_else(PoisonError::into_inner))
    }

    pub fn address_of(&self, file: &Path) -> Option<String> {
        file.exists()
            .then(|| format!("{}{}", self.front, self.key_of(file)))
    }

    fn key_of(&self, file: &Path) -> String {
        self.with(|known| {
            if let Some(key) = known.keys.get(file) {
                return key.clone();
            }
            let key = random_key();
            known.keys.insert(file.to_path_buf(), key.clone());
            let shown = Shown::Kept(file.to_path_buf());
            known.shown.insert(key.clone(), shown);
            key
        })
    }

    pub fn place(&self) -> Place {
        let key = random_key();
        let prefix = format!("{}{key}/", self.front);
        Place { key, prefix }
    }

    pub fn open_live(&self, live: Live) -> Option<(String, String)> {
        let address = live.address()?;
        let key = live.place.key.clone();
        let shown = Shown::Live(Arc::new(live));
        self.with(|known| known.shown.insert(key.clone(), shown));
        Some((key, address))
    }

    pub fn open_site(&self, site: Site) -> Option<(String, String)> {
        let key = random_key();
        let address = format!("{}{key}", self.sites.get()?);
        self.with(|known| known.shown.insert(key.clone(), Shown::Site(site)));
        Some((key, address))
    }

    pub fn close(&self, key: &str) {
        if let Some(Shown::Live(live)) = self.with(|known| known.shown.remove(key)) {
            live.close();
        }
    }

    fn shown(&self, key: &str) -> Option<Shown> {
        self.with(|known| known.shown.get(key).cloned())
    }

    pub fn has_page(&self, path: &str) -> bool {
        let (key, _) = parted(path);
        matches!(self.shown(key), Some(Shown::Kept(_) | Shown::Live(_)))
    }

    pub fn has_site(&self, path: &str) -> bool {
        matches!(self.shown(path), Some(Shown::Site(_)))
    }

    pub fn open_sites(&self) -> Vec<Site> {
        self.with(|known| {
            let sites = known.shown.values().filter_map(|shown| match shown {
                Shown::Site(site) => Some(site.clone()),
                _ => None,
            });
            sites.collect()
        })
    }

    pub fn answer(&self, path: &str) -> Answer {
        let (key, rest) = parted(path);
        match self.shown(key) {
            Some(Shown::Kept(file)) if rest.is_empty() => match fs::read(file) {
                Ok(html) => answer(200, (HTML, false), None, dressed(&html)),
                Err(_) => nothing(None),
            },
            Some(Shown::Live(live)) => of_live(&live, rest),
            _ => nothing(None),
        }
    }

    pub fn answer_site(&self, path: &str) -> Answer {
        match self.shown(path) {
            Some(Shown::Site(site)) => wrapper::around(Some(&site)),
            _ => wrapper::around(None),
        }
    }
}

fn parted(path: &str) -> (&str, &str) {
    let path = path.split('?').next().unwrap_or_default();
    path.split_once('/').unwrap_or((path, ""))
}

fn of_live(live: &Live, asked: &str) -> Answer {
    let own = Some(live.place.prefix.as_str());
    let Some(served) = live.file(asked) else {
        return nothing(own);
    };
    let kind = (served.mime(), served.is_shared());
    let body = match served {
        Served::Document => dressed(live.html.as_bytes()),
        Served::File { bytes, .. } => bytes,
    };
    answer(200, kind, own, body)
}

fn nothing(own: Option<&str>) -> Answer {
    answer(404, (HTML, false), own, Vec::new())
}

fn answer(
    status: u16,
    (mime, is_shared): (&str, bool),
    own: Option<&str>,
    body: Vec<u8>,
) -> Answer {
    let mut headers = vec![
        ("Content-Type", mime.into()),
        ("Content-Security-Policy", policy::of_page(own)),
        ("Referrer-Policy", "no-referrer".into()),
        ("X-DNS-Prefetch-Control", "off".into()),
        ("X-Content-Type-Options", "nosniff".into()),
        ("Cache-Control", "no-store".into()),
    ];
    if is_shared {
        headers.push(("Access-Control-Allow-Origin", "*".into()));
    }
    Answer {
        status,
        headers,
        body,
    }
}

fn doctype_end(html: &str) -> Option<usize> {
    let start = html.len() - html.trim_start().len();
    let head = html.get(start..start + DOCTYPE.len())?;
    let end = html[start..].find('>')?;
    head.eq_ignore_ascii_case(DOCTYPE)
        .then_some(start + end + 1)
}

fn dressed(html: &[u8]) -> Vec<u8> {
    let html = String::from_utf8_lossy(html);
    let html = html.trim_start_matches('\u{feff}');
    let (doctype, rest) = match doctype_end(html) {
        Some(end) => html.split_at(end),
        None => ("<!doctype html>", html),
    };
    format!("{doctype}<style>{STYLE}</style><script>{SCRIPT}</script>{rest}").into_bytes()
}
