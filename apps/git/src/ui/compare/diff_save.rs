use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::Path;

const BOM: &[u8] = b"\xEF\xBB\xBF";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Disk {
    pub hash: u64,
    pub final_newline: bool,
    pub bom: bool,
}

pub fn hash(bytes: &[u8]) -> u64 {
    let mut h = DefaultHasher::new();
    bytes.hash(&mut h);
    h.finish()
}

impl Disk {
    pub fn of(bytes: &[u8]) -> Option<Disk> {
        let bom = bytes.starts_with(BOM);
        let text = std::str::from_utf8(if bom { &bytes[BOM.len()..] } else { bytes }).ok()?;
        Some(Disk {
            hash: hash(bytes),
            final_newline: text.ends_with('\n'),
            bom,
        })
    }

    pub fn render(&self, lines: &[String]) -> Vec<u8> {
        let mut text = lines.join("\n");
        if self.final_newline && !lines.is_empty() {
            text.push('\n');
        }
        let mut out = if self.bom { BOM.to_vec() } else { Vec::new() };
        out.extend_from_slice(text.as_bytes());
        out
    }
}

pub fn save(repo: &Path, path: &str, disk: &Disk, lines: &[String]) -> Result<Disk, String> {
    let file = repo.join(path);
    let now =
        fs::read(&file).map_err(|e| format!("{path} could not be read before saving: {e}"))?;
    if hash(&now) != disk.hash {
        return Err(format!(
            "{path} changed on disk since it was opened, so it was not saved."
        ));
    }
    let bytes = disk.render(lines);
    fs::write(&file, &bytes).map_err(|e| format!("{path} could not be saved: {e}"))?;
    Ok(Disk {
        hash: hash(&bytes),
        ..*disk
    })
}
