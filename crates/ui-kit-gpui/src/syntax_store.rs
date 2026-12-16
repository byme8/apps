use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use gpui::{App, Global, Rgba, SharedString, Task};
use serde::Deserialize;

use crate::appearance_store::{stamp, write_atomic};
use crate::syntax::{SyntaxColors, SyntaxRole};
use crate::theme::{self, SyntaxPair};

const POLL: Duration = Duration::from_secs(1);
const HEADER: &str = "# Syntax colours for Git. One \"#RRGGBB\" value per role, for dark and for light mode.\n# Save the file and Git recolours within a second. A role left out keeps its built-in colour.\n";

#[derive(Clone, Debug, Default)]
pub struct SyntaxStatus {
    pub path: Option<PathBuf>,
    pub error: Option<SharedString>,
}

impl Global for SyntaxStatus {}

pub fn status(cx: &App) -> SyntaxStatus {
    cx.try_global::<SyntaxStatus>().cloned().unwrap_or_default()
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    #[serde(default)]
    dark: BTreeMap<String, String>,
    #[serde(default)]
    light: BTreeMap<String, String>,
}

pub fn hex_text(c: Rgba) -> String {
    let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("#{:02X}{:02X}{:02X}", byte(c.r), byte(c.g), byte(c.b))
}

fn parse_hex(value: &str) -> Option<Rgba> {
    let digits = value.trim().strip_prefix('#').unwrap_or(value.trim());
    if digits.len() != 6 || !digits.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    u32::from_str_radix(digits, 16).ok().map(theme::hex)
}

fn fill(
    mode: &str,
    values: &BTreeMap<String, String>,
    base: SyntaxColors,
) -> Result<SyntaxColors, String> {
    let mut colors = base;
    for (name, value) in values {
        let role = SyntaxRole::from_name(name)
            .filter(|r| *r != SyntaxRole::Plain)
            .ok_or_else(|| format!("{mode}: unknown role \"{name}\""))?;
        let color = parse_hex(value)
            .ok_or_else(|| format!("{mode}.{name}: \"{value}\" is not a #RRGGBB colour"))?;
        colors.set(role, color);
    }
    Ok(colors)
}

pub fn parse(
    text: &str,
    dark_base: SyntaxColors,
    light_base: SyntaxColors,
) -> Result<SyntaxPair, String> {
    if text.trim().is_empty() {
        return Ok(SyntaxPair {
            dark: dark_base,
            light: light_base,
        });
    }
    let file: File = serde_yaml_ng::from_str(text).map_err(|e| e.to_string())?;
    Ok(SyntaxPair {
        dark: fill("dark", &file.dark, dark_base)?,
        light: fill("light", &file.light, light_base)?,
    })
}

pub fn default_text() -> String {
    let mut out = String::from(HEADER);
    for (mode, colors) in [("dark", SyntaxColors::DARK), ("light", SyntaxColors::LIGHT)] {
        out.push_str(&format!("{mode}:\n"));
        for role in SyntaxRole::ALL.into_iter().skip(1) {
            let value = hex_text(colors.color(role, colors.variable));
            out.push_str(&format!("  {}: \"{value}\"\n", role.name()));
        }
    }
    out
}

pub fn ensure_default(path: &Path) -> io::Result<()> {
    if path.exists() {
        return Ok(());
    }
    write_atomic(path, &default_text())
}

pub fn load(path: &Path) -> Result<Option<SyntaxPair>, String> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(err) => return Err(err.to_string()),
    };
    let base = theme::base_pair();
    parse(&text, base.dark, base.light).map(Some)
}

pub fn apply_saved(path: &Path, cx: &mut App) {
    let error = match load(path) {
        Ok(pair) => {
            theme::set_syntax_override(pair, cx);
            None
        }
        Err(err) => Some(SharedString::from(err)),
    };
    cx.set_global(SyntaxStatus {
        path: Some(path.to_path_buf()),
        error,
    });
    cx.refresh_windows();
}

pub fn watch(path: PathBuf, cx: &mut App) -> Task<()> {
    let mut seen = stamp(&path).ok().flatten();
    cx.spawn(async move |cx| {
        loop {
            cx.background_executor().timer(POLL).await;
            let Ok(now) = stamp(&path) else {
                continue;
            };
            if now == seen {
                continue;
            }
            seen = now;
            cx.update(|cx| apply_saved(&path, cx));
        }
    })
}

pub fn follow(path: PathBuf, cx: &mut App) {
    apply_saved(&path, cx);
    watch(path, cx).detach();
}

#[cfg(test)]
#[path = "syntax_store_tests.rs"]
mod tests;
