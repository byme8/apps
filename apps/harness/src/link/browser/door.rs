use std::collections::BTreeSet;
use std::sync::{Arc, Mutex, PoisonError};

use async_tungstenite::tungstenite::handshake::server::Request;

use crate::desk::{Watch, WindowName};
use crate::pages::serve::random_key;
use crate::thread::ThreadId;

const TERMINAL: &str = "terminal";

#[derive(Clone)]
pub struct OpenWindows(Arc<Mutex<BTreeSet<WindowName>>>);

impl Default for OpenWindows {
    fn default() -> Self {
        Self(Arc::new(Mutex::new(BTreeSet::from([WindowName::Main]))))
    }
}

impl OpenWindows {
    fn with<T>(&self, act: impl FnOnce(&mut BTreeSet<WindowName>) -> T) -> T {
        act(&mut self.0.lock().unwrap_or_else(PoisonError::into_inner))
    }

    pub fn add(&self, name: WindowName) -> bool {
        self.with(|open| open.insert(name))
    }

    pub fn remove(&self, name: WindowName) -> bool {
        self.with(|open| open.remove(&name))
    }

    fn has(&self, name: WindowName) -> bool {
        self.with(|open| open.contains(&name))
    }
}

pub enum Entry {
    Window(WindowName),
    Terminal(WindowName, Watch),
}

#[derive(Clone)]
pub struct Door {
    token: String,
    origin: String,
    link: String,
    windows: OpenWindows,
}

fn number(query: &str, name: &str) -> Option<u16> {
    let mut parts = query.split('&').filter_map(|part| part.split_once('='));
    parts.find(|(own, _)| *own == name)?.1.parse().ok()
}

fn watch(thread: &str, query: Option<&str>) -> Option<Watch> {
    let query = query?;
    Some(Watch {
        thread: ThreadId(thread.parse().ok()?),
        cols: number(query, "cols")?,
        rows: number(query, "rows")?,
    })
}

impl Door {
    pub fn new(origin: String, link: String, windows: OpenWindows) -> Self {
        Self {
            token: random_key(),
            origin,
            link,
            windows,
        }
    }

    pub fn address_of(&self, name: WindowName) -> String {
        let document = match name {
            WindowName::Main => "",
            further => further.document(),
        };
        let Self {
            token,
            origin,
            link,
            ..
        } = self;
        format!("{origin}/{document}?link={link}/{token}/{}", name.label())
    }

    pub fn entry(&self, request: &Request) -> Option<Entry> {
        let origin = request.headers().get("Origin")?;
        if origin.as_bytes() != self.origin.as_bytes() {
            return None;
        }
        let (path, query) = (request.uri().path(), request.uri().query());
        let mut parts = path.strip_prefix('/')?.split('/');
        if parts.next() != Some(self.token.as_str()) {
            return None;
        }
        let name = WindowName::of_label(parts.next()?);
        let name = name.filter(|name| self.windows.has(*name))?;
        match (parts.next(), parts.next(), parts.next()) {
            (None, ..) => Some(Entry::Window(name)),
            (Some(TERMINAL), Some(thread), None) => {
                Some(Entry::Terminal(name, watch(thread, query)?))
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ORIGIN: &str = "http://127.0.0.1:1";

    fn door() -> Door {
        Door::new(
            ORIGIN.into(),
            "ws://127.0.0.1:2".into(),
            OpenWindows::default(),
        )
    }

    fn asked(path: &str, origin: &str) -> Request {
        let request = Request::builder().uri(path).header("Origin", origin);
        request.body(()).expect("a request")
    }

    fn window(door: &Door, path: &str, origin: &str) -> Option<WindowName> {
        match door.entry(&asked(path, origin))? {
            Entry::Window(name) => Some(name),
            Entry::Terminal(..) => None,
        }
    }

    #[test]
    fn a_window_is_let_in_only_while_the_desk_has_it_open() {
        let door = door();
        let path = |name: &str| format!("/{}/{name}", door.token);
        let enters = |name| window(&door, &path(name), ORIGIN);

        assert_eq!(enters("main"), Some(WindowName::Main));
        assert_eq!(enters("settings"), None);
        door.windows.add(WindowName::Settings);
        assert_eq!(enters("settings"), Some(WindowName::Settings));
        door.windows.remove(WindowName::Settings);
        assert_eq!(enters("settings"), None);
        assert_eq!(enters("other"), None);
        assert_eq!(enters("main/more"), None);
    }

    #[test]
    fn nobody_enters_without_the_token_and_the_origin() {
        let door = door();
        let path = format!("/{}/main", door.token);

        assert_eq!(window(&door, "/main", ORIGIN), None);
        assert_eq!(window(&door, "/0/main", ORIGIN), None);
        assert_eq!(window(&door, &path, "http://example.com"), None);
        assert_eq!(window(&door, &format!("/{}", door.token), ORIGIN), None);
    }

    #[test]
    fn a_terminal_names_its_thread_and_its_size() {
        let door = door();
        let enters = |rest: &str| {
            let path = format!("/{}/main/terminal/{rest}", door.token);
            match door.entry(&asked(&path, ORIGIN))? {
                Entry::Terminal(_, watch) => Some((watch.thread.0, watch.cols, watch.rows)),
                Entry::Window(_) => None,
            }
        };

        assert_eq!(enters("7?cols=80&rows=24"), Some((7, 80, 24)));
        assert_eq!(enters("7"), None);
        assert_eq!(enters("x?cols=80&rows=24"), None);
    }
}
