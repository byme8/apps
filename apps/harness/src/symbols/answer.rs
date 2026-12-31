pub const ANSWER_MAX: usize = 8_000;
const FOOTER_ROOM: usize = 160;
const LEFT_OUT_ROOM: usize = 100;
const ROWS_MAX: usize = 25;
const HEAD_ROOM: usize = 500;
pub const INCOMPLETE: &str = " · index incomplete";

pub struct Rows<'a> {
    pub before: &'a str,
    pub word: &'a str,
    pub after: String,
    pub rows: Vec<String>,
    pub title: Option<(usize, &'a str)>,
}

pub fn paged(head: &str, body: &str, from: usize) -> Result<String, String> {
    let total = body.chars().count();
    if from > 0 && from >= total {
        return Err(format!(
            "There is nothing from {from} on: the text has {total} characters."
        ));
    }
    let head: String = head.chars().take(ANSWER_MAX / 4).collect();
    let room = ANSWER_MAX - LEFT_OUT_ROOM - head.chars().count();
    if from == 0 && total <= room {
        return Ok(format!("{head}{body}"));
    }
    let part: String = body.chars().skip(from).take(room - FOOTER_ROOM).collect();
    let mut taken = part.chars().count();
    let mut part = part.as_str();
    if from + taken >= total {
        return Ok(format!("{head}{part}\n\n[{from}-{total} of {total}]"));
    }
    if let Some(at) = part.rfind('\n')
        && at > part.len() / 2
    {
        part = &part[..=at];
        taken = part.chars().count();
    }
    let next = from + taken;
    Ok(format!(
        "{head}{part}\n[{from}-{next} of {total} · next from: {next}]"
    ))
}

impl Rows<'_> {
    pub fn page(&self, from: usize) -> Result<String, String> {
        let total = self.rows.len();
        let start = from.saturating_sub(1);
        if start >= total {
            return Err(format!(
                "There is no row {from}: the answer has {}.",
                counted(total, "row")
            ));
        }
        let mut text = String::new();
        let mut room = ANSWER_MAX - HEAD_ROOM;
        let mut end = start;
        for row in self.rows[start..].iter().take(ROWS_MAX) {
            let size = row.chars().count() + 1;
            if size > room && end > start {
                break;
            }
            if let Some((at, title)) = self.title
                && (at == end || (at < start && end == start))
            {
                text.push_str(title);
                text.push('\n');
            }
            text.push_str(&shortened(row, room));
            text.push('\n');
            room = room.saturating_sub(size);
            end += 1;
        }
        let count = counted(total, self.word);
        let range = if start == 0 && end == total {
            count
        } else {
            format!("{}-{end} of {count}", start + 1)
        };
        let next = if end < total {
            format!(" · next from: {}", end + 1)
        } else {
            String::new()
        };
        let head = format!("{}{range}{}{next}", self.before, self.after);
        Ok(format!("{head}\n{}", text.trim_end()))
    }
}

pub fn lines(count: usize) -> String {
    counted(count, "line")
}

pub fn counted(count: usize, word: &str) -> String {
    let ending = if count == 1 { "" } else { "s" };
    format!("{count} {word}{ending}")
}

pub fn shortened(text: &str, most: usize) -> String {
    let mut short: String = text.chars().take(most).collect();
    if short.len() < text.len() {
        short.push('…');
    }
    short
}
