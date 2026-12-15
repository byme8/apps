use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;

use flume::{Receiver, Sender};
use gpui::{App, Global, ImageSource, RenderImage, SharedString};
use image::{Frame, RgbaImage};

use crate::item::Target;

#[path = "icons_mac_cg.rs"]
mod cg;

pub const SIZE_PX: f32 = 20.0;
const BATCH: usize = 8;

pub const APP_WINDOW: char = '\u{E5DA}';
pub const GEAR: char = '\u{E270}';
pub const GLOBE: char = '\u{E288}';
pub const MAGNIFYING_GLASS: char = '\u{E30C}';
pub const PLUS: char = '\u{E3D4}';
pub const TERMINAL: char = '\u{EAE8}';

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Icon {
    Glyph(char),
    Brand(&'static str),
    Shell { name: SharedString, fallback: char },
}

impl Icon {
    pub fn for_target(target: &Target, show_app_icons: bool) -> Self {
        let shell = |name: String| Icon::Shell {
            name: name.into(),
            fallback: APP_WINDOW,
        };
        match target {
            Target::App { .. } | Target::StoreApp { .. } if !show_app_icons => {
                Icon::Glyph(APP_WINDOW)
            }
            Target::Program { path, .. } if !show_app_icons && Path::new(path).is_absolute() => {
                Icon::Glyph(APP_WINDOW)
            }
            Target::App { path } => shell(path.clone()),
            Target::StoreApp { aumid } => shell(aumid.clone()),
            Target::Program { path, .. } if Path::new(path).is_absolute() => shell(path.clone()),
            Target::Program { .. } => Icon::Glyph(APP_WINDOW),
            Target::SuiteApp { dir, .. } => Icon::Brand(crate::brand::app_icon(dir)),
            Target::Url { .. } => Icon::Glyph(GLOBE),
            Target::Shell { .. } | Target::Status { .. } => Icon::Glyph(TERMINAL),
        }
    }
}

type Key = (SharedString, u32);
type Pixels = (u32, u32, Vec<u8>);

struct State {
    ready: HashMap<Key, Arc<RenderImage>>,
    pending: HashSet<Key>,
    failed: HashSet<SharedString>,
    requests: Sender<Key>,
}

#[derive(Clone)]
struct Cache(Rc<RefCell<State>>);

impl Global for Cache {}

pub fn image(name: SharedString) -> ImageSource {
    ImageSource::Custom(Arc::new(move |window, cx| {
        let size = (SIZE_PX * window.scale_factor()).round() as u32;
        lookup(&name, size, cx).map(Ok)
    }))
}

pub fn failed(name: &str, cx: &App) -> bool {
    cx.try_global::<Cache>()
        .is_some_and(|c| c.0.borrow().failed.contains(name))
}

pub fn reset(cx: &mut App) {
    if let Some(cache) = cx.try_global::<Cache>().cloned() {
        let mut s = cache.0.borrow_mut();
        s.failed.clear();
        s.pending.clear();
        drop(s);
        cx.refresh_windows();
    }
}

fn lookup(name: &SharedString, size: u32, cx: &mut App) -> Option<Arc<RenderImage>> {
    let cache = cache(cx);
    let mut s = cache.0.borrow_mut();
    let key = (name.clone(), size);
    if let Some(image) = s.ready.get(&key) {
        return Some(image.clone());
    }
    if !s.failed.contains(name) && s.pending.insert(key.clone()) {
        let _ = s.requests.send(key);
    }
    None
}

fn cache(cx: &mut App) -> Cache {
    if let Some(c) = cx.try_global::<Cache>() {
        return c.clone();
    }
    let (requests, inbox) = flume::unbounded::<Key>();
    let (done, results) = flume::unbounded::<Vec<(Key, Option<Pixels>)>>();
    let _ = std::thread::Builder::new()
        .name("icon-loader".into())
        .spawn(move || worker(inbox, done));
    let cache = Cache(Rc::new(RefCell::new(State {
        ready: HashMap::new(),
        pending: HashSet::new(),
        failed: HashSet::new(),
        requests,
    })));
    let state = cache.0.clone();
    cx.spawn(async move |cx| {
        while let Ok(batch) = results.recv_async().await {
            {
                let mut s = state.borrow_mut();
                for (key, pixels) in batch {
                    s.pending.remove(&key);
                    match pixels.and_then(render_image) {
                        Some(image) => {
                            s.ready.insert(key, image);
                        }
                        None => {
                            s.failed.insert(key.0);
                        }
                    }
                }
            }
            cx.update(|cx| cx.refresh_windows());
        }
    })
    .detach();
    cx.set_global(cache.clone());
    cache
}

fn render_image((w, h, bgra): Pixels) -> Option<Arc<RenderImage>> {
    let buffer = RgbaImage::from_raw(w, h, bgra)?;
    Some(Arc::new(RenderImage::new([Frame::new(buffer)])))
}

fn worker(inbox: Receiver<Key>, done: Sender<Vec<(Key, Option<Pixels>)>>) {
    while let Ok(first) = inbox.recv() {
        let mut queue: Vec<Key> = std::iter::once(first).chain(inbox.try_iter()).collect();
        while !queue.is_empty() {
            let rest = queue.split_off(queue.len().min(BATCH));
            let batch = queue
                .into_iter()
                .map(|key| {
                    let pixels = cg::load(&key.0, key.1);
                    (key, pixels)
                })
                .collect();
            if done.send(batch).is_err() {
                return;
            }
            queue = rest;
        }
    }
}
