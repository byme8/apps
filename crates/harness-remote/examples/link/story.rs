mod digits;
mod ends;
mod links;
mod pairing;

use std::net::{Ipv4Addr, TcpListener};
use std::path::{Path, PathBuf};
use std::time::Instant;

use super::Shown;
use super::process::{Clock, Process};
use super::proxy::Proxy;

pub struct Stage {
    clock: Clock,
    folder: PathBuf,
    port: u16,
    proxy: Proxy,
    host: Process,
}

pub struct Asked {
    question: String,
    key: String,
    digits: String,
}

impl Stage {
    fn title(&self, text: &str) {
        println!();
        self.clock.print("", &format!("== {text}"));
    }

    fn note(&self, text: &str) {
        self.clock.print("story", text);
    }

    fn device(&self, name: &str) -> Shown<Process> {
        let folder = self.folder.join(name);
        Process::start(self.clock, name, &["client", name], &folder)
    }

    fn link(&mut self, extra: &str) -> Shown<String> {
        self.host.say(format!("invite {extra}").trim_end())?;
        let line = self.host.wait("link ", 5)?;
        Ok(line.trim_start_matches("link ").to_string())
    }

    fn asked(&self) -> Shown<Asked> {
        let line = self.host.wait("asks ", 5)?;
        let words: Vec<&str> = line.split(' ').collect();
        Ok(Asked {
            question: words[1].to_string(),
            key: words[2].to_string(),
            digits: digits_in(&line)?,
        })
    }

    fn same(&self, digits: &str, asked: &Asked) -> Shown {
        if digits != asked.digits {
            return Err("the two sides show different digits".into());
        }
        self.note(&format!("both sides show {digits}"));
        Ok(())
    }

    fn yes(&mut self, asked: &Asked) -> Shown {
        self.host
            .say(&format!("yes {} {}", asked.question, asked.key))
    }

    fn pair(&mut self, name: &str) -> Shown<(Process, Asked)> {
        let mut device = self.device(name)?;
        let link = self.link("")?;
        device.say(&format!("pair {link}"))?;
        let asked = self.asked()?;
        self.yes(&asked)?;
        device.wait("live", 5)?;
        Ok((device, asked))
    }
}

fn digits_in(line: &str) -> Shown<String> {
    let (_, digits) = line.split_once("digits ").ok_or("no digits")?;
    Ok(digits.to_string())
}

fn start_host(clock: Clock, folder: &Path, port: u16, proxy: &Proxy) -> Shown<Process> {
    let at = format!("127.0.0.1:{}", proxy.port);
    let words = ["host", &port.to_string(), &at];
    Process::start(clock, "Mac A", &words, &folder.join("host"))
}

pub fn tell() -> Shown {
    let clock = Clock(Instant::now());
    let folder = std::env::temp_dir().join(format!("harness-link-{}", std::process::id()));
    let port = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?
        .local_addr()?
        .port();
    let proxy = Proxy::start(port)?;
    let host = start_host(clock, &folder, port, &proxy)?;
    let mut stage = Stage {
        clock,
        folder,
        port,
        proxy,
        host,
    };
    stage.host.wait("sharing", 5)?;
    let told = scenes(&mut stage);
    std::fs::remove_dir_all(&stage.folder)?;
    told?;
    stage.title("everything was seen");
    Ok(())
}

fn scenes(stage: &mut Stage) -> Shown {
    let mut phone = pairing::slowly_allowed(stage)?;
    pairing::refused(stage)?;
    links::cut(stage, &mut phone)?;
    links::stalled_and_not_answered(stage, &phone)?;
    links::broken_while_asking(stage)?;
    digits::new_each_time(stage)?;
    links::killed(stage, &phone)?;
    ends::versions(stage)?;
    ends::races(stage)?;
    ends::unpaired(stage, phone)?;
    ends::sharing_off(stage)
}
