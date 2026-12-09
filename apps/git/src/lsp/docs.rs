use std::path::{Path, PathBuf};

use serde_json::json;

use super::actor::{Actor, Doc};
use super::{init, language_id};

impl Actor {
    pub fn open_doc(&mut self, owner: u64, path: PathBuf, text: String) {
        if !self.start_attempted {
            self.ensure_started();
        }
        match self.docs.get_mut(&path) {
            Some(doc) => {
                doc.owners.insert(owner);
                self.set_text(&path, text);
            }
            None => {
                self.track(path.clone(), text);
                if let Some(doc) = self.docs.get_mut(&path) {
                    doc.owners.insert(owner);
                }
            }
        }
    }

    pub fn track(&mut self, path: PathBuf, text: String) {
        let doc = Doc {
            text,
            version: 1,
            ..Doc::default()
        };
        self.docs.insert(path.clone(), doc);
        if self.initialized {
            self.did_open(&path);
        }
    }

    pub fn change_doc(&mut self, owner: u64, path: &Path, text: String) {
        if self
            .docs
            .get(path)
            .is_some_and(|d| d.owners.contains(&owner))
        {
            self.set_text(path, text);
        }
    }

    fn set_text(&mut self, path: &Path, text: String) {
        let live = self.initialized && self.covers(path);
        let Some(doc) = self.docs.get_mut(path) else {
            return;
        };
        if doc.text == text {
            return;
        }
        doc.version += 1;
        doc.text = text;
        if live {
            let params = json!({
                "textDocument": { "uri": init::uri(path), "version": doc.version },
                "contentChanges": [{ "text": doc.text }],
            });
            self.notify("textDocument/didChange", params);
        }
    }

    pub fn did_open(&mut self, path: &Path) {
        let Some(doc) = self.docs.get(path).filter(|_| self.covers(path)) else {
            return;
        };
        let params = json!({ "textDocument": {
            "uri": init::uri(path),
            "languageId": language_id(path),
            "version": doc.version,
            "text": doc.text,
        }});
        self.notify("textDocument/didOpen", params);
    }

    pub fn close_doc(&mut self, owner: u64, path: &Path) {
        let Some(doc) = self.docs.get_mut(path) else {
            return;
        };
        if !doc.owners.remove(&owner) || !doc.owners.is_empty() {
            return;
        }
        self.docs.remove(path);
        if self.initialized && self.covers(path) {
            let doc = json!({ "textDocument": { "uri": init::uri(path) } });
            self.notify("textDocument/didClose", doc);
        }
    }

    pub fn close_owner(&mut self, owner: u64) {
        let held: Vec<PathBuf> = self
            .docs
            .iter()
            .filter(|(_, d)| d.owners.contains(&owner))
            .map(|(p, _)| p.clone())
            .collect();
        for path in held {
            self.close_doc(owner, &path);
        }
    }
}
