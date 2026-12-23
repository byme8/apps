use std::fs::File;
use std::io::{self, ErrorKind, Read};
use std::path::Path;

const LENGTH: usize = 320;
const FLAGS: usize = 9;
const PAGE: usize = 12;
const HEAD: usize = 16;
const MOST: usize = 20;
const FULL: usize = 24;
const REST: usize = 28;
const SLOTS: [usize; 2] = [64, 192];
const VERSION: u8 = 3;

fn number(header: &[u8; LENGTH], at: usize) -> u64 {
    let bytes = [header[at], header[at + 1], header[at + 2], header[at + 3]];
    u64::from(u32::from_le_bytes(bytes))
}

fn declared(header: &[u8; LENGTH]) -> Option<u64> {
    let [page, head, most, full, rest] =
        [PAGE, HEAD, MOST, FULL, REST].map(|at| number(header, at));
    let of_full = full.checked_mul(head + most)?.checked_mul(page)?;
    let of_rest = if rest > 0 {
        (head + rest).checked_mul(page)?
    } else {
        0
    };
    page.checked_add(of_full)?.checked_add(of_rest)
}

pub fn is_cut_off(path: &Path) -> io::Result<bool> {
    let mut file = match File::open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(false),
        Err(e) => return Err(e),
    };
    let length = file.metadata()?.len();
    if length < LENGTH as u64 {
        return Ok(true);
    }
    let mut header = [0; LENGTH];
    file.read_exact(&mut header)?;
    let primary = SLOTS[usize::from(header[FLAGS] & 1)];
    let is_known = header[primary] == VERSION;
    Ok(is_known && declared(&header).is_none_or(|declared| length < declared))
}
