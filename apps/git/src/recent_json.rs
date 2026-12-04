use std::path::PathBuf;

use crate::recent::{Recent, same};

fn quote(s: &str) -> String {
    let mut out = String::from('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

pub fn to_json(list: &[Recent]) -> String {
    let rows: Vec<String> = list
        .iter()
        .map(|r| {
            let active = r.active.as_ref().map_or_else(String::new, |a| {
                format!(", \"active\": {}", quote(&a.to_string_lossy()))
            });
            format!(
                "  {{\"path\": {}, \"opened\": {}{active}}}",
                quote(&r.path.to_string_lossy()),
                r.opened
            )
        })
        .collect();
    format!("[\n{}\n]\n", rows.join(",\n"))
}

struct Reader<'a> {
    chars: std::iter::Peekable<std::str::Chars<'a>>,
}

impl Reader<'_> {
    fn skip(&mut self) {
        while self.chars.next_if(|c| c.is_whitespace()).is_some() {}
    }

    fn eat(&mut self, want: char) -> bool {
        self.skip();
        self.chars.next_if_eq(&want).is_some()
    }

    fn string(&mut self) -> Option<String> {
        if !self.eat('"') {
            return None;
        }
        let mut out = String::new();
        loop {
            match self.chars.next()? {
                '"' => return Some(out),
                '\\' => match self.chars.next()? {
                    'n' => out.push('\n'),
                    't' => out.push('\t'),
                    'r' => out.push('\r'),
                    'b' => out.push('\u{8}'),
                    'f' => out.push('\u{c}'),
                    'u' => {
                        let hex: String = (0..4).filter_map(|_| self.chars.next()).collect();
                        out.push(char::from_u32(u32::from_str_radix(&hex, 16).ok()?)?);
                    }
                    c => out.push(c),
                },
                c => out.push(c),
            }
        }
    }

    fn number(&mut self) -> Option<u64> {
        self.skip();
        let mut digits = String::new();
        while let Some(c) = self.chars.next_if(|c| c.is_ascii_digit() || *c == '.') {
            digits.push(c);
        }
        digits.split('.').next()?.parse().ok()
    }

    fn list(&mut self, close: char, mut item: impl FnMut(&mut Self) -> Option<()>) -> Option<()> {
        if self.eat(close) {
            return Some(());
        }
        loop {
            item(self)?;
            if self.eat(close) {
                return Some(());
            }
            if !self.eat(',') {
                return None;
            }
        }
    }

    fn any(&mut self) -> Option<()> {
        self.skip();
        match *self.chars.peek()? {
            '"' => self.string().map(drop),
            '{' => {
                self.chars.next();
                self.list('}', |r| {
                    r.string()?;
                    r.eat(':').then_some(())?;
                    r.any()
                })
            }
            '[' => {
                self.chars.next();
                self.list(']', Self::any)
            }
            c if c == '-' || c.is_ascii_alphanumeric() => {
                let mut word = String::new();
                while let Some(c) = self
                    .chars
                    .next_if(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '+' | '.'))
                {
                    word.push(c);
                }
                (matches!(word.as_str(), "true" | "false" | "null") || word.parse::<f64>().is_ok())
                    .then_some(())
            }
            _ => None,
        }
    }

    fn entry(&mut self) -> Option<Recent> {
        if !self.eat('{') {
            return None;
        }
        let (mut path, mut opened, mut active) = (None, 0, None);
        self.list('}', |r| {
            let key = r.string()?;
            r.eat(':').then_some(())?;
            match key.as_str() {
                "path" => path = Some(r.string()?),
                "opened" => opened = r.number()?,
                "active" => active = Some(PathBuf::from(r.string()?)),
                _ => r.any()?,
            }
            Some(())
        })?;
        Some(Recent {
            path: PathBuf::from(path?),
            opened,
            active,
        })
    }
}

pub fn parse(text: &str) -> Option<Vec<Recent>> {
    let mut r = Reader {
        chars: text.chars().peekable(),
    };
    if !r.eat('[') {
        return None;
    }
    let mut list: Vec<Recent> = Vec::new();
    r.list(']', |r| {
        let entry = r.entry()?;
        if !list.iter().any(|e| same(&e.path, &entry.path)) {
            list.push(entry);
        }
        Some(())
    })?;
    r.skip();
    r.chars.peek().is_none().then_some(list)
}
