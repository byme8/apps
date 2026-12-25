use std::fs;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::path::{Path, PathBuf};

use super::{LONGEST_LINE, PLACE, Place, REPLY_WAIT, Reply, Request, VERSION, Wants};
use super::{own_program, places};

fn registered(state_dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(places(state_dir)) else {
        return Vec::new();
    };
    entries
        .filter_map(|entry| Some(entry.ok()?.path()))
        .filter(|path| path.extension().is_some_and(|kind| kind == PLACE))
        .collect()
}

fn ask(place: &Place, wants: &Wants) -> io::Result<Reply> {
    let address = SocketAddr::from((Ipv4Addr::LOCALHOST, place.port));
    let mut stream = TcpStream::connect_timeout(&address, REPLY_WAIT)?;
    stream.set_write_timeout(Some(REPLY_WAIT))?;
    stream.set_read_timeout(Some(REPLY_WAIT))?;
    let mut line = serde_json::to_string(&Request {
        version: VERSION,
        token: place.token.clone(),
        wants: wants.clone(),
    })?;
    line.push('\n');
    stream.write_all(line.as_bytes())?;
    let mut said = String::new();
    BufReader::new(stream.take(LONGEST_LINE)).read_line(&mut said)?;
    Ok(serde_json::from_str(&said)?)
}

fn shows(file: &Path, program: &Path, wants: &Wants) -> bool {
    let place = fs::read(file)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Place>(&bytes).ok());
    let Some(place) = place.filter(|place| place.program == program) else {
        return false;
    };
    match ask(&place, wants) {
        Ok(reply) => reply == Reply::Shown,
        Err(error) => {
            if error.kind() == io::ErrorKind::ConnectionRefused {
                let _ = fs::remove_file(file);
            }
            false
        }
    }
}

pub fn shown_elsewhere(state_dir: &Path, wants: &Wants) -> bool {
    own_program().is_some_and(|program| {
        registered(state_dir)
            .iter()
            .any(|file| shows(file, &program, wants))
    })
}
