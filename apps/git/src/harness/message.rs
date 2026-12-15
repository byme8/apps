pub const CONTEXT_CHARS: usize = 64;
pub const OPEN: char = '\u{27e6}';
pub const CLOSE: char = '\u{27e7}';

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Snippet {
    pub path: String,
    pub old_side: bool,
    pub lines: Option<(u32, u32)>,
    pub text: String,
    pub before: String,
    pub after: String,
}

fn offset(lines: &[String], (line, at): (u32, usize)) -> usize {
    let line = line as usize;
    let start: usize = lines.iter().take(line).map(|l| l.len() + 1).sum();
    start + at.min(lines.get(line).map_or(0, String::len))
}

impl Snippet {
    pub fn with_context(
        mut self,
        lines: &[String],
        start: (u32, usize),
        end: (u32, usize),
    ) -> Self {
        let file = lines.join("\n");
        let (from, to) = (
            offset(lines, start),
            offset(lines, end).max(offset(lines, start)),
        );
        let (Some(head), Some(body), Some(tail)) =
            (file.get(..from), file.get(from..to), file.get(to..))
        else {
            return self;
        };
        let kept = head.chars().count().saturating_sub(CONTEXT_CHARS);
        let before: String = head.chars().skip(kept).collect();
        let after: String = tail.chars().take(CONTEXT_CHARS).collect();
        self.before = if kept > 0 {
            format!("\u{2026}{before}")
        } else {
            before
        };
        self.after = if tail.chars().count() > CONTEXT_CHARS {
            format!("{after}\u{2026}")
        } else {
            after
        };
        self.text = body.to_string();
        self
    }

    pub fn has_context(&self) -> bool {
        !self.before.is_empty() || !self.after.is_empty()
    }
}

fn fence(text: &str) -> String {
    let mut longest = 0;
    let mut run = 0;
    for c in text.chars() {
        run = if c == '`' { run + 1 } else { 0 };
        longest = longest.max(run);
    }
    "`".repeat((longest + 1).max(3))
}

fn language(path: &str) -> &str {
    path.rsplit_once('.')
        .map(|(_, ext)| ext)
        .filter(|ext| !ext.contains(['/', '\\']))
        .unwrap_or("")
}

pub fn compose(snippet: &Snippet, comment: &str) -> String {
    let lines = match snippet.lines {
        Some((a, b)) if a == b => format!(", line {a}"),
        Some((a, b)) => format!(", lines {a}-{b}"),
        None => String::new(),
    };
    let side = if snippet.old_side {
        " (old version)"
    } else {
        ""
    };
    let (note, body) = if snippet.has_context() {
        let note =
            format!(" (the cited text is between {OPEN} and {CLOSE}, with the text around it)");
        let body = format!(
            "{}{OPEN}{}{CLOSE}{}",
            snippet.before, snippet.text, snippet.after
        );
        (note, body)
    } else {
        (
            String::new(),
            snippet.text.trim_end_matches('\n').to_string(),
        )
    };
    let fence = fence(&body);
    format!(
        "In `{}`{lines}{side}{note}:\n\n{fence}{}\n{body}\n{fence}\n\n{}\n",
        snippet.path,
        language(&snippet.path),
        comment.trim()
    )
}
