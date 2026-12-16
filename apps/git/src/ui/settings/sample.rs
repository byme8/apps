use std::collections::BTreeMap;

use ui_kit_gpui::diff_view::StyleSpan;
use ui_kit_gpui::theme::SyntaxRole;

use crate::syntax::{self, Lang};
use crate::ui::compare::spans;

pub const RUST: &str = r#"/// Reads the config and prints each entry.
#[derive(Debug, Clone)]
pub struct Entry<'a> { name: &'a str, size: u64 }

fn load(path: &str, limit: usize) -> Result<Vec<Entry>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let total = text.len() * 2 + 0x10;
    println!("loaded {total} bytes\n");
    if limit > MAX_SIZE && !text.is_empty() { return Ok(Vec::new()); }
    Ok(self.items.iter().map(|e| e.size).collect())
}"#;

pub const TSX: &str = r#"import { useState } from "react";
// Shows a counter with a label.
export function Counter({ label, start = 0 }: Props) {
  const [count, setCount] = useState<number>(start);
  return <button className="counter" onClick={() => setCount(count + 1)}>{label}: {count}</button>;
}"#;

pub struct Sample {
    pub lines: Vec<String>,
    pub spans: Vec<Vec<StyleSpan>>,
}

pub fn sample(lang: Lang, text: &str) -> Sample {
    let roles = syntax::highlight(lang, text);
    Sample {
        lines: text.lines().map(str::to_owned).collect(),
        spans: spans(&roles),
    }
}

pub fn samples() -> [Sample; 2] {
    [sample(Lang::Rust, RUST), sample(Lang::Tsx, TSX)]
}

pub type Emitted = BTreeMap<&'static str, (SyntaxRole, String)>;

pub fn emitted() -> Emitted {
    let mut out = BTreeMap::new();
    for (lang, text) in [(Lang::Rust, RUST), (Lang::Tsx, TSX)] {
        let lines: Vec<&str> = text.lines().collect();
        for (line, roles) in lines.iter().zip(syntax::highlight(lang, text)) {
            for (range, role) in roles {
                if role == SyntaxRole::Plain || line[range.clone()].trim().is_empty() {
                    continue;
                }
                out.entry(role.name())
                    .or_insert_with(|| (role, line[range].to_owned()));
            }
        }
    }
    out
}
