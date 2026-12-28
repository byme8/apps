const ESCAPE: u8 = 0x1b;
const LONGEST: usize = 256 * 1024;

#[derive(Default)]
pub struct Tail(Vec<u8>);

fn is_whole(sequence: &[u8]) -> bool {
    let Some((kind, rest)) = sequence[1..].split_first() else {
        return false;
    };
    let is_given_up = rest.iter().any(|byte| matches!(byte, 0x18 | 0x1a));
    is_given_up
        || match kind {
            b'[' => rest.iter().any(|byte| matches!(byte, 0x40..=0x7e)),
            b']' => rest.contains(&0x07),
            b'P' | b'X' | b'^' | b'_' => false,
            0x20..=0x2f => rest.iter().any(|byte| matches!(byte, 0x30..=0x7e)),
            _ => true,
        }
}

fn begun_letter(bytes: &[u8]) -> &[u8] {
    let end = bytes.len();
    let starts = (end.saturating_sub(3)..end).rev();
    let start = starts.into_iter().find(|at| bytes[*at] & 0xc0 != 0x80);
    let Some(start) = start else { return &[] };
    let wanted = match bytes[start] {
        0xc2..=0xdf => 2,
        0xe0..=0xef => 3,
        0xf0..=0xf4 => 4,
        _ => 1,
    };
    if end - start < wanted {
        &bytes[start..]
    } else {
        &[]
    }
}

impl Tail {
    pub fn follow(&mut self, bytes: &[u8]) {
        match bytes.iter().rposition(|byte| *byte == ESCAPE) {
            Some(at) => self.0 = bytes[at..].to_vec(),
            None if self.0.is_empty() => {
                self.0.extend(begun_letter(bytes));
                return;
            }
            None => self.0.extend(bytes),
        }
        if self.0[0] != ESCAPE || is_whole(&self.0) {
            self.0 = begun_letter(&self.0).to_vec();
        } else if self.0.len() > LONGEST {
            self.0.clear();
        }
    }

    pub fn begun(&self) -> &[u8] {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn after(parts: &[&str]) -> Vec<u8> {
        let mut tail = Tail::default();
        for part in parts {
            tail.follow(part.as_bytes());
        }
        tail.begun().to_vec()
    }

    #[test]
    fn what_is_whole_leaves_nothing() {
        for parts in [
            &["plain\r\n"][..],
            &["\x1b[31", "mred"],
            &["\x1b]0;title", "\x07"],
            &["\x1b]0;title", "\x1b", "\\"],
            &["\x1b(", "0"],
            &["\x1bPq", "more\x1b\\end"],
            &["\x1b7"],
            &["\x1b[3\x18"],
        ] {
            assert_eq!(after(parts), b"", "{parts:?}");
        }
    }

    #[test]
    fn what_has_begun_is_kept_until_it_ends() {
        assert_eq!(after(&["red\x1b[3", "1;"]), b"\x1b[31;");
        assert_eq!(after(&["\x1b"]), b"\x1b");
        assert_eq!(after(&["\x1b]0;a", "b"]), b"\x1b]0;ab");
        assert_eq!(after(&["\x1b]0;ab\x1b"]), b"\x1b");
        assert_eq!(after(&["\x1b]0;ab\x1b[1"]), b"\x1b[1");
    }

    #[test]
    fn a_letter_cut_in_two_is_kept() {
        let mut tail = Tail::default();
        let letter = "\u{1f642}".as_bytes();
        tail.follow(&[b"a", &letter[..2]].concat());
        assert_eq!(tail.begun(), &letter[..2]);
        tail.follow(&letter[2..3]);
        assert_eq!(tail.begun(), &letter[..3]);
        tail.follow(&letter[3..]);
        assert_eq!(tail.begun(), b"");
    }
}
