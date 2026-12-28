pub mod check;
#[cfg(test)]
mod tests;
pub mod wrapper;

use tauri::Url;

const SCHEME: &str = "http";
const NUMBERED_SIX: &str = "[::1]";
const HOSTS: [&str; 3] = ["localhost", "127.0.0.1", NUMBERED_SIX];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Site(Url);

pub fn is_local(url: &Url) -> bool {
    let is_named = url.host_str().is_some_and(|host| HOSTS.contains(&host));
    url.scheme() == SCHEME && is_named
}

pub fn named(url: &Url) -> String {
    let host = url.host_str().unwrap_or_default();
    match url.port() {
        Some(port) => format!("{host}:{port}"),
        None => host.to_string(),
    }
}

impl Site {
    pub fn of(url: &Url) -> Option<Self> {
        let has_name = !url.username().is_empty() || url.password().is_some();
        (is_local(url) && !has_name).then(|| Self(url.clone()))
    }

    pub fn url(&self) -> &str {
        self.0.as_str()
    }

    pub fn name(&self) -> String {
        named(&self.0)
    }

    pub fn is_numbered_six(&self) -> bool {
        self.0.host_str() == Some(NUMBERED_SIX)
    }
}
