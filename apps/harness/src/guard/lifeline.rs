use std::io::BufRead;

use super::family::Happened;

pub fn heard(has_ended: bool) -> Happened {
    let mut stdin = std::io::stdin().lock();
    match stdin.fill_buf().map(<[u8]>::to_vec) {
        Ok(said) if !has_ended && !said.is_empty() => {
            stdin.consume(said.len());
            Happened::Asked(String::from_utf8_lossy(&said).into_owned())
        }
        _ => Happened::AppEnded,
    }
}
