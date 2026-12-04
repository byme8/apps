use std::fmt::Write as _;
use std::path::PathBuf;
use std::sync::OnceLock;

use gpui::{App, Bounds, Global, IntoElement, Pixels, SharedString, Styled, canvas};

use crate::inspect::{self, InspectEntry};

pub const SNAPSHOT_VARIABLE: &str = "UI_KIT_SNAPSHOT";

fn target() -> Option<&'static PathBuf> {
    static PATH: OnceLock<Option<PathBuf>> = OnceLock::new();
    PATH.get_or_init(|| std::env::var_os(SNAPSHOT_VARIABLE).map(PathBuf::from))
        .as_ref()
}

static HARNESS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn enable_for_harness() {
    HARNESS.store(true, std::sync::atomic::Ordering::Relaxed);
}

pub fn requested() -> bool {
    target().is_some() || HARNESS.load(std::sync::atomic::Ordering::Relaxed)
}

#[derive(Default)]
struct Written(String);

impl Global for Written {}

fn place(b: &Bounds<Pixels>) -> String {
    let n = |p: Pixels| f32::from(p).round() as i64;
    format!(
        "{},{} {}x{}",
        n(b.origin.x),
        n(b.origin.y),
        n(b.size.width),
        n(b.size.height)
    )
}

fn visible(e: &InspectEntry) -> bool {
    e.clip.intersects(&e.bounds)
}

pub fn layout_text(window: gpui::Size<Pixels>, entries: &[InspectEntry]) -> String {
    let n = |p: Pixels| f32::from(p).round() as i64;
    let mut text = String::new();
    let _ = writeln!(text, "window {}x{}", n(window.width), n(window.height));
    for e in entries.iter().filter(|e| visible(e)) {
        let _ = writeln!(
            text,
            "{}{} {}",
            "  ".repeat(e.depth + 1),
            e.name,
            place(&e.bounds)
        );
    }
    text
}

fn write(text: String, cx: &mut App) {
    let Some(path) = target() else {
        return;
    };
    let written = cx.default_global::<Written>();
    if written.0 == text {
        return;
    }
    let partial = path.with_extension("partial");
    if std::fs::write(&partial, &text).is_ok() && std::fs::rename(&partial, path).is_ok() {
        written.0 = text;
    }
}

pub fn probe() -> impl IntoElement {
    canvas(
        |_, _, _| (),
        |_, _, window, cx| {
            if !requested() {
                return;
            }
            let text = layout_text(window.viewport_size(), inspect::entries(cx));
            write(text, cx);
        },
    )
    .absolute()
    .size_0()
}

pub fn tag(name: impl Into<SharedString>) -> Option<impl IntoElement> {
    if !requested() {
        return None;
    }
    let name = name.into();
    Some(
        canvas(
            move |bounds, window, cx| inspect::mark(window, cx, name, bounds),
            |_, _, _, _| (),
        )
        .absolute()
        .inset_0(),
    )
}

pub fn control(kind: &str, label: &str, enabled: bool) -> Option<impl IntoElement> {
    if !requested() {
        return None;
    }
    let state = if enabled { "" } else { " disabled" };
    tag(format!("{kind} \"{label}\"{state}"))
}
