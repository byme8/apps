use std::fmt::{self, Display, Formatter};

const MARK_LENGTH: usize = 6;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Address {
    pub path: String,
    pub name: String,
    pub mark: Option<String>,
}

impl Address {
    pub fn parse(text: &str) -> Result<Self, String> {
        let text = text.trim();
        let at = text
            .match_indices('#')
            .map(|(at, _)| at)
            .find(|at| super::is_source(&text[..*at]))
            .or_else(|| text.find('#'));
        let parts = at.map(|at| (&text[..at], &text[at + 1..]));
        let Some((path, name)) = parts.filter(|(path, name)| !path.is_empty() && !name.is_empty())
        else {
            return Err(format!(
                "“{text}” is not an address. An address is path#Name, for example \
                 src/main.rs#main; the outline of a file gives the names in it."
            ));
        };
        let (name, mark) = match name.rsplit_once('@') {
            Some((name, mark)) if is_mark(mark) => (name, Some(mark.to_string())),
            _ => (name, None),
        };
        Ok(Self {
            path: path.to_string(),
            name: name.to_string(),
            mark,
        })
    }
}

impl Display for Address {
    fn fmt(&self, out: &mut Formatter) -> fmt::Result {
        write!(out, "{}#{}", self.path, self.name)?;
        match &self.mark {
            Some(mark) => write!(out, "@{mark}"),
            None => Ok(()),
        }
    }
}

pub fn ends_marked(name: &str) -> bool {
    name.rsplit_once('@').is_some_and(|(_, mark)| is_mark(mark))
}

fn is_mark(text: &str) -> bool {
    text.len() == MARK_LENGTH && text.bytes().all(|byte| byte.is_ascii_hexdigit())
}

pub fn mark(text: &str) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in text.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    let folded = (hash ^ (hash >> 24) ^ (hash >> 48)) & 0x00ff_ffff;
    format!("{folded:06x}")
}
