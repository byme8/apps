use std::fs::{self, OpenOptions};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::time::Duration;

use flume::{Receiver, Sender};

use super::{LONGEST_LINE, PLACE, Place, REPLY_WAIT, Reply, Request, VERSION, Wants};
use super::{own_program, places, private_dir, private_file};

const ANSWER_WAIT: Duration = Duration::from_millis(800);
const TOKEN_BYTES: usize = 32;

pub struct Asked {
    pub wants: Wants,
    answer: Sender<bool>,
}

impl Asked {
    pub fn is_awaited(&self) -> bool {
        !self.answer.is_disconnected()
    }

    pub fn answer(&self, is_shown: bool) {
        let _ = self.answer.send(is_shown);
    }
}

pub struct Listening {
    pub requests: Receiver<Asked>,
    file: PathBuf,
}

impl Listening {
    pub fn stop(&self) {
        let _ = fs::remove_file(&self.file);
    }
}

fn token() -> io::Result<String> {
    let mut bytes = [0; TOKEN_BYTES];
    getrandom::fill(&mut bytes).map_err(io::Error::other)?;
    Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
}

fn write_private(file: &Path, text: &str) -> io::Result<()> {
    if let Some(parent) = file.parent() {
        private_dir(parent)?;
    }
    let mut options = OpenOptions::new();
    options.write(true).create(true).truncate(true);
    let unfinished = file.with_extension("tmp");
    private_file(&mut options)
        .open(&unfinished)?
        .write_all(text.as_bytes())?;
    fs::rename(&unfinished, file)
}

pub fn listen(state_dir: &Path) -> io::Result<Listening> {
    let program = own_program().ok_or(io::ErrorKind::NotFound)?;
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    let port = listener.local_addr()?.port();
    let token = token()?;
    let place = Place {
        program,
        port,
        token: token.clone(),
    };
    let file = places(state_dir).join(format!("{}.{PLACE}", std::process::id()));
    write_private(&file, &serde_json::to_string(&place)?)?;
    let (asks, requests) = flume::unbounded();
    std::thread::Builder::new()
        .name("open-windows".into())
        .spawn(move || {
            for stream in listener.incoming().flatten() {
                if asks.is_disconnected() {
                    return;
                }
                let _ = serve(stream, &token, &asks);
            }
        })?;
    Ok(Listening { requests, file })
}

fn serve(mut stream: TcpStream, token: &str, asks: &Sender<Asked>) -> io::Result<()> {
    stream.set_read_timeout(Some(REPLY_WAIT))?;
    stream.set_write_timeout(Some(REPLY_WAIT))?;
    let mut line = String::new();
    BufReader::new((&stream).take(LONGEST_LINE)).read_line(&mut line)?;
    let request: Request = serde_json::from_str(&line)?;
    if request.token != token || request.version != VERSION {
        return Ok(());
    }
    let (answer, answered) = flume::bounded(1);
    let wants = request.wants;
    let is_asked = asks.send(Asked { wants, answer }).is_ok();
    let is_shown = is_asked && answered.recv_timeout(ANSWER_WAIT).unwrap_or(false);
    let reply = if is_shown {
        Reply::Shown
    } else {
        Reply::NotHere
    };
    let mut reply = serde_json::to_string(&reply)?;
    reply.push('\n');
    stream.write_all(reply.as_bytes())
}
