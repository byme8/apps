use lsp_types::PositionEncodingKind;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Encoding {
    Utf8,
    Utf16,
    Utf32,
}

impl Encoding {
    pub fn from_kind(kind: Option<&PositionEncodingKind>) -> Self {
        match kind.map(|k| k.as_str()) {
            Some("utf-8") => Encoding::Utf8,
            Some("utf-32") => Encoding::Utf32,
            _ => Encoding::Utf16,
        }
    }

    pub fn to_lsp(self, line: &str, byte: usize) -> u32 {
        let byte = floor_char_boundary(line, byte);
        let prefix = &line[..byte];
        let units = match self {
            Encoding::Utf8 => prefix.len(),
            Encoding::Utf16 => prefix.encode_utf16().count(),
            Encoding::Utf32 => prefix.chars().count(),
        };
        units as u32
    }

    pub fn byte_offset(self, line: &str, units: u32) -> usize {
        let units = units as usize;
        if self == Encoding::Utf8 {
            return floor_char_boundary(line, units);
        }
        let mut seen = 0;
        for (byte, ch) in line.char_indices() {
            if seen >= units {
                return byte;
            }
            seen += match self {
                Encoding::Utf16 => ch.len_utf16(),
                _ => 1,
            };
        }
        line.len()
    }
}

fn floor_char_boundary(line: &str, byte: usize) -> usize {
    let mut byte = byte.min(line.len());
    while !line.is_char_boundary(byte) {
        byte -= 1;
    }
    byte
}

pub fn line_of(text: &str, line: u32) -> &str {
    let raw = text.split('\n').nth(line as usize).unwrap_or("");
    raw.strip_suffix('\r').unwrap_or(raw)
}
