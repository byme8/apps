use std::borrow::Cow;

use super::model::{Row, Section};

fn holds(row: &Row, section: &Section, words: &[String]) -> bool {
    let folder = row.folder.as_deref().unwrap_or_default();
    let group = row.group.as_deref().unwrap_or(&section.name);
    let text = format!("{} {folder} {group} {}", row.title, row.agent).to_lowercase();
    words.iter().all(|word| text.contains(word))
}

pub fn found<'a>(sections: &'a [Section], query: &str) -> Cow<'a, [Section]> {
    let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
    if words.is_empty() {
        return Cow::Borrowed(sections);
    }
    let mut found: Vec<Section> = Vec::new();
    for section in sections {
        let rows = section
            .rows
            .iter()
            .filter(|row| holds(row, section, &words));
        let rows: Vec<Row> = rows
            .map(|row| Row {
                level: 0,
                below: 0,
                ..row.clone()
            })
            .collect();
        if !rows.is_empty() {
            found.push(Section {
                key: section.key.clone(),
                name: section.name.clone(),
                tooltip: section.tooltip.clone(),
                collapsed: false,
                rows,
            });
        }
    }
    Cow::Owned(found)
}
