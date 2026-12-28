use std::borrow::Cow;
use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use tauri::utils::assets::{AssetKey, AssetsIter, CspHash};
use tauri::{AppHandle, Assets, Context, Manager, Wry};

use crate::desk::aside;

const NOW: &str = "now";
const BETWEEN_LOOKS: Duration = Duration::from_millis(100);

#[derive(Clone)]
struct Folder(PathBuf);

impl Folder {
    fn now(&self) -> Option<String> {
        fs::read_to_string(self.0.join(NOW)).ok()
    }

    fn read(&self, name: &str) -> Option<Vec<u8>> {
        fs::read(self.0.join(self.now()?).join(name)).ok()
    }
}

struct Live {
    folder: Folder,
    built_in: Box<dyn Assets<Wry>>,
}

impl Assets<Wry> for Live {
    fn get(&self, key: &AssetKey) -> Option<Cow<'_, [u8]>> {
        let name = key.as_ref().trim_start_matches('/');
        self.folder.read(name).map(Cow::Owned)
    }

    fn iter(&self) -> Box<AssetsIter<'_>> {
        self.built_in.iter()
    }

    fn csp_hashes(&self, html: &AssetKey) -> Box<dyn Iterator<Item = CspHash<'_>> + '_> {
        self.built_in.csp_hashes(html)
    }
}

struct Nothing;

impl Assets<Wry> for Nothing {
    fn get(&self, _: &AssetKey) -> Option<Cow<'_, [u8]>> {
        None
    }

    fn iter(&self) -> Box<AssetsIter<'_>> {
        Box::new(std::iter::empty())
    }

    fn csp_hashes(&self, _: &AssetKey) -> Box<dyn Iterator<Item = CspHash<'_>> + '_> {
        Box::new(std::iter::empty())
    }
}

pub fn read_from(context: &mut Context<Wry>, folder: PathBuf) {
    let built_in = context.set_assets(Box::new(Nothing));
    let folder = Folder(folder);
    context.set_assets(Box::new(Live { folder, built_in }));
}

pub fn follow(app: AppHandle, folder: PathBuf) {
    let folder = Folder(folder);
    aside("harness-live", move || {
        let mut shown = folder.now();
        loop {
            std::thread::sleep(BETWEEN_LOOKS);
            let now = folder.now();
            if now.is_none() || now == shown {
                continue;
            }
            for window in app.webview_windows().values() {
                let _ = window.reload();
            }
            shown = now;
        }
    });
}
