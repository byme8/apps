use unicode_normalization::UnicodeNormalization;

const TERMINATORS: [char; 8] = ['.', '!', '?', '…', '‽', '。', '！', '？'];

fn is_invisible(c: char) -> bool {
    matches!(c,
        '\u{00AD}' | '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2060}'..='\u{2064}'
        | '\u{2066}'..='\u{206F}' | '\u{FEFF}')
}

fn is_ignorable(c: char) -> bool {
    is_invisible(c)
        || matches!(c,
            '\u{034F}' | '\u{061C}' | '\u{115F}' | '\u{1160}' | '\u{17B4}' | '\u{17B5}'
            | '\u{180B}'..='\u{180F}' | '\u{3164}' | '\u{FE00}'..='\u{FE0F}' | '\u{FFA0}'
            | '\u{FFF0}'..='\u{FFF8}' | '\u{E0000}'..='\u{E0FFF}')
}

fn is_combining_mark(c: char) -> bool {
    matches!(c, '\u{0300}'..='\u{036F}' | '\u{1AB0}'..='\u{1AFF}' | '\u{1DC0}'..='\u{1DFF}' | '\u{20D0}'..='\u{20FF}')
}

fn fold_width(c: char) -> char {
    match c {
        '\u{FF01}'..='\u{FF5E}' => char::from_u32(c as u32 - 0xFEE0).unwrap_or(c),
        '\u{3000}' => ' ',
        _ => c,
    }
}

pub fn normalize(text: &str) -> String {
    let cleaned: String = text.nfc().filter(|c| !is_invisible(*c)).collect();
    collapse_whitespace(&cleaned)
}

pub fn collapse_whitespace(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn matching_key(text: &str) -> String {
    let folded: String = text
        .nfc()
        .flat_map(char::to_lowercase)
        .map(fold_width)
        .collect();
    let kept: String = folded
        .chars()
        .filter_map(|c| {
            if c.is_whitespace() {
                Some(' ')
            } else if is_ignorable(c) || !(c.is_alphanumeric() || is_combining_mark(c)) {
                None
            } else {
                Some(c)
            }
        })
        .collect();
    collapse_whitespace(&kept)
}

fn is_newline(c: char) -> bool {
    matches!(
        c,
        '\n' | '\r' | '\u{0B}' | '\u{0C}' | '\u{85}' | '\u{2028}' | '\u{2029}'
    )
}

pub fn sentence_segments(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut segments = Vec::new();
    let mut current = String::new();
    let mut index = 0;

    while index < chars.len() {
        let c = chars[index];
        current.push(c);
        index += 1;

        if is_newline(c) {
            segments.push(std::mem::take(&mut current));
            continue;
        }
        if !TERMINATORS.contains(&c) {
            continue;
        }

        let mut terminator_end = index;
        while terminator_end < chars.len() && TERMINATORS.contains(&chars[terminator_end]) {
            terminator_end += 1;
        }
        let mut separator_end = terminator_end;
        while separator_end < chars.len() && chars[separator_end].is_whitespace() {
            separator_end += 1;
        }

        if separator_end == chars.len() || separator_end > terminator_end {
            current.extend(&chars[index..separator_end]);
            segments.push(std::mem::take(&mut current));
            index = separator_end;
        }
    }

    if !current.is_empty() {
        segments.push(current);
    }
    segments
}
