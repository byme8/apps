use std::fs;
use std::os::unix::fs::symlink;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

use crate::pages::open::{Asked, read};
use crate::pages::serve::{Answer, Shelf};
use crate::store::tests::support::Scratch;

pub const SECRET: &str = "the secret";
pub const FRONT: &str = "page://localhost/";

pub struct Folders(pub Scratch);

pub struct Opened {
    pub shelf: Shelf,
    pub prefix: String,
    pub html: String,
}

impl Folders {
    pub fn new() -> Self {
        let folders = Self(Scratch::new());
        folders.write("secret.txt", SECRET);
        folders.write("secret.css", SECRET);
        folders.write("work/.env", SECRET);
        folders.write("work/site/.hidden/a.css", SECRET);
        folders
    }

    pub fn write(&self, name: &str, bytes: impl AsRef<[u8]>) {
        let file = self.0.file(name);
        fs::create_dir_all(file.parent().expect("a folder")).expect("a folder of the test's own");
        fs::write(file, bytes).expect("a file of the test's own");
    }

    pub fn link(&self, from: &str, to: &str) {
        symlink(self.0.file(to), self.0.file(from)).expect("a link");
    }

    pub fn opened(&self, page: &str, html: &str) -> Opened {
        self.write(page, html);
        let shelf = Shelf::with_addresses(FRONT);
        let asked = Asked {
            source: self.0.file(page),
            folder: self.0.file("work"),
            copy: None,
        };
        let read = read(&asked, shelf.place(), &AtomicBool::new(false));
        let live = read.expect("a page").live;
        let (prefix, html) = (live.place.prefix.clone(), live.html.clone());
        shelf.open_live(live).expect("an address");
        Opened {
            shelf,
            prefix,
            html,
        }
    }

    pub fn real(&self, name: &str) -> PathBuf {
        self.0.file(name).canonicalize().expect("a file")
    }
}

pub fn header<'a>(answer: &'a Answer, named: &str) -> Option<&'a str> {
    let mut headers = answer.headers.iter();
    let found = headers.find(|(name, _)| *name == named);
    found.map(|(_, value)| value.as_str())
}

impl Opened {
    pub fn answer(&self, path: &str) -> Answer {
        let key = self.prefix.strip_prefix(FRONT).expect("an address of ours");
        let answer = self.shelf.answer(&format!("{key}{path}"));
        let policy = header(&answer, "Content-Security-Policy").expect("a policy");
        assert!(policy.contains(&format!(
            "script-src 'unsafe-inline' 'unsafe-eval' data: blob: {}",
            self.prefix
        )));
        assert!(policy.ends_with("sandbox allow-scripts allow-forms"));
        assert_eq!(header(&answer, "X-Content-Type-Options"), Some("nosniff"));
        assert_eq!(header(&answer, "Referrer-Policy"), Some("no-referrer"));
        answer
    }

    pub fn gives(&self, path: &str) -> bool {
        let answer = self.answer(path);
        assert_eq!(answer.status == 200, !answer.body.is_empty(), "{path}");
        assert!(
            !String::from_utf8_lossy(&answer.body).contains(SECRET),
            "{path}"
        );
        answer.status == 200
    }

    pub fn text(&self, path: &str) -> String {
        String::from_utf8(self.answer(path).body).expect("a text")
    }
}
