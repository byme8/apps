use std::fs;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::path::Path;

use super::{LONGEST_LINE, Place, REPLY_WAIT, Reply, Request, VERSION, Wants};

pub fn ask(place: &Path, wants: &Wants) -> io::Result<Reply> {
    let Place { port, token } = serde_json::from_slice(&fs::read(place)?)?;
    let address = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    let mut stream = TcpStream::connect_timeout(&address, REPLY_WAIT)?;
    stream.set_write_timeout(Some(REPLY_WAIT))?;
    stream.set_read_timeout(Some(REPLY_WAIT))?;
    let request = Request {
        version: VERSION,
        token,
        wants: wants.clone(),
    };
    let mut line = serde_json::to_string(&request)?;
    line.push('\n');
    stream.write_all(line.as_bytes())?;
    let mut said = String::new();
    BufReader::new(stream.take(LONGEST_LINE)).read_line(&mut said)?;
    Ok(serde_json::from_str(&said)?)
}
