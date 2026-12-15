#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LabelKind {
    Head,
    Local,
    Remote,
    Tag,
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefLabel {
    pub name: String,
    pub kind: LabelKind,
}

#[derive(Debug, Clone)]
pub struct Commit {
    pub hash: String,
    pub parents: Vec<String>,
    pub author: String,
    pub time: i64,
    pub subject: String,
    pub refs: Vec<RefLabel>,
}

const FORMAT: &str = "%H%x1f%P%x1f%an%x1f%ae%x1f%at%x1f%D%x1f%s";
const FORMAT_MARKED: &str = "%m%x1f%H%x1f%P%x1f%an%x1f%ae%x1f%at%x1f%D%x1f%s";

pub fn format_arg() -> String {
    format!("--format={FORMAT}")
}

pub fn format_marked_arg() -> String {
    format!("--format={FORMAT_MARKED}")
}

fn parse_labels(decorations: &str) -> Vec<RefLabel> {
    let mut labels = Vec::new();
    for item in decorations.split(", ").filter(|s| !s.is_empty()) {
        if let Some(target) = item.strip_prefix("HEAD -> ") {
            labels.push(RefLabel {
                name: "HEAD".into(),
                kind: LabelKind::Head,
            });
            labels.push(label(target));
        } else if item == "HEAD" {
            labels.push(RefLabel {
                name: "HEAD".into(),
                kind: LabelKind::Head,
            });
        } else {
            labels.push(label(item.strip_prefix("tag: ").unwrap_or(item)));
        }
    }
    labels
}

fn label(full: &str) -> RefLabel {
    if let Some(n) = full.strip_prefix("refs/heads/") {
        RefLabel {
            name: n.into(),
            kind: LabelKind::Local,
        }
    } else if let Some(n) = full.strip_prefix("refs/remotes/") {
        RefLabel {
            name: n.into(),
            kind: LabelKind::Remote,
        }
    } else if let Some(n) = full.strip_prefix("refs/tags/") {
        RefLabel {
            name: n.into(),
            kind: LabelKind::Tag,
        }
    } else {
        RefLabel {
            name: full.into(),
            kind: LabelKind::Other,
        }
    }
}

pub fn parse_commit(record: &[u8]) -> Option<Commit> {
    let text = String::from_utf8_lossy(record);
    let mut f = text.splitn(7, '\x1f');
    let hash = f.next()?.trim_start_matches('\n').to_string();
    let parents = f
        .next()?
        .split(' ')
        .filter(|p| !p.is_empty())
        .map(str::to_string)
        .collect();
    let author = f.next()?.to_string();
    f.next()?;
    let time = f.next()?.parse().unwrap_or(0);
    let refs = parse_labels(f.next()?);
    let subject = f.next()?.to_string();
    if hash.is_empty() {
        return None;
    }
    Some(Commit {
        hash,
        parents,
        author,
        time,
        subject,
        refs,
    })
}

pub fn parse_marked(record: &[u8]) -> Option<(char, Commit)> {
    let text = String::from_utf8_lossy(record);
    let (mark, rest) = text.split_once('\x1f')?;
    let mark = mark.trim_start_matches('\n').chars().next()?;
    Some((mark, parse_commit(rest.as_bytes())?))
}

#[cfg(test)]
#[path = "record_tests.rs"]
mod tests;
