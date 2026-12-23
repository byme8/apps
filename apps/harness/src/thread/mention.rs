use std::ops::Range;

const MARK: char = '@';
const QUOTE: char = '"';

pub fn write(path: &str) -> String {
    if path.contains(char::is_whitespace) {
        format!("{MARK}{QUOTE}{path}{QUOTE}")
    } else {
        format!("{MARK}{path}")
    }
}

pub fn at(text: &str, caret: usize) -> Option<Range<usize>> {
    let before = text.get(..caret)?;
    let opens_word = |at: &usize| {
        let previous = before[..*at].chars().next_back();
        previous.is_none_or(char::is_whitespace)
    };
    let start = before
        .match_indices(MARK)
        .map(|(at, _)| at)
        .rfind(opens_word)?;
    let path = start + MARK.len_utf8();
    let written = &text[path..];
    let length = match written.strip_prefix(QUOTE) {
        Some(quoted) => {
            let line = quoted.split('\n').next().unwrap_or_default();
            match line.find(QUOTE) {
                Some(closing) => closing + 2 * QUOTE.len_utf8(),
                None => (caret - path).clamp(QUOTE.len_utf8(), QUOTE.len_utf8() + line.len()),
            }
        }
        None => written.find(char::is_whitespace).unwrap_or(written.len()),
    };
    let end = path + length;
    (caret <= end).then_some(start..end)
}

pub fn typed(text: &str, word: &Range<usize>, caret: usize) -> String {
    let path = text.get(word.start + MARK.len_utf8()..caret);
    path.unwrap_or_default().trim_matches(QUOTE).to_string()
}
