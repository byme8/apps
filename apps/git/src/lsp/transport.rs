use std::io::{BufRead, BufReader, ErrorKind, Read, Write};
use std::sync::mpsc::Sender;

use serde_json::Value;

use super::actor::Msg;

const MAX_BODY: usize = 64 << 20;
const MAX_HEADER_LINE: u64 = 8 << 10;

pub fn write_message(out: &mut impl Write, message: &Value) -> std::io::Result<()> {
    let body = serde_json::to_vec(message)?;
    write!(out, "Content-Length: {}\r\n\r\n", body.len())?;
    out.write_all(&body)?;
    out.flush()
}

fn invalid(message: String) -> std::io::Error {
    std::io::Error::new(ErrorKind::InvalidData, message)
}

fn read_message(reader: &mut impl BufRead) -> std::io::Result<Option<Vec<u8>>> {
    let mut length = None;
    let mut headers = false;
    let mut line = String::new();
    loop {
        line.clear();
        if reader.by_ref().take(MAX_HEADER_LINE).read_line(&mut line)? == 0 {
            return Ok(None);
        }
        if !line.ends_with('\n') {
            return Err(invalid("a header line is too long or unterminated".into()));
        }
        let header = line.trim_end();
        if header.is_empty() {
            if headers {
                break;
            }
            continue;
        }
        headers = true;
        if let Some((name, value)) = header.split_once(':')
            && name.trim().eq_ignore_ascii_case("content-length")
        {
            let parsed = value.trim().parse::<usize>();
            length = Some(parsed.map_err(|_| invalid(format!("bad Content-Length: {value}")))?);
        }
    }
    let length = length.ok_or_else(|| invalid("a message without Content-Length".into()))?;
    if length > MAX_BODY {
        return Err(invalid(format!(
            "a {length}-byte message is over the 64 MB limit"
        )));
    }
    let mut body = vec![0; length];
    reader.read_exact(&mut body)?;
    Ok(Some(body))
}

pub fn spawn_reader(source: impl Read + Send + 'static, generation: u64, to: Sender<Msg>) {
    std::thread::Builder::new()
        .name("lsp-reader".into())
        .spawn(move || {
            let mut reader = BufReader::with_capacity(1 << 16, source);
            loop {
                let body = match read_message(&mut reader) {
                    Ok(Some(body)) => body,
                    Ok(None) => break,
                    Err(e) if e.kind() == ErrorKind::InvalidData => {
                        let _ = to.send(Msg::ProtocolError(generation, e.to_string()));
                        return;
                    }
                    Err(_) => break,
                };
                let Ok(value) = serde_json::from_slice::<Value>(&body) else {
                    continue;
                };
                if to.send(Msg::Incoming(generation, value)).is_err() {
                    return;
                }
            }
            let _ = to.send(Msg::Closed(generation));
        })
        .expect("spawn lsp reader thread");
}
