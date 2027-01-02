use std::collections::HashSet;
use std::io::stdin;
use std::net::{Ipv4Addr, TcpListener};
use std::path::Path;
use std::{fs, io};

use harness_remote::link::{Host, HostEvent, Ourselves};
use harness_remote::seal::{Address, PublicKey};
use harness_remote::wire::{DeviceKind, FromHost, Id};

use super::Shown;
use super::files::{lines, ourselves};

fn print(event: HostEvent) {
    match event {
        HostEvent::InvitationUsed => println!("the code is used"),
        HostEvent::Asks {
            question,
            key,
            name,
            device,
            digits,
        } => {
            let name = name.as_str();
            println!("asks {question} {key} {name:?} {device:?}, digits {digits}");
        }
        HostEvent::AskEnded { question } => println!("question {question} ended"),
        HostEvent::Entered {
            link, key, name, ..
        } => println!("entered {link} {key} {:?}", name.as_str()),
        HostEvent::Said { link, message } => println!("heard from {link}: {message:?}"),
        HostEvent::Left { link } => println!("left {link}"),
        HostEvent::Outdated { sentence } => println!("outdated: {sentence}"),
    }
}

fn start(ourselves: &Ourselves, run: &Id, port: u16, paired: &Path) -> Shown<Host> {
    let keys = lines(paired).into_iter().map(|key| key.parse());
    let keys = keys.collect::<Result<HashSet<PublicKey>, _>>()?;
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port))?;
    println!("sharing with {} paired devices", keys.len());
    let host = Host::start(listener, ourselves.clone(), run.clone(), keys, print)?;
    Ok(host)
}

fn save(path: &Path, keep: impl Fn(&String) -> bool, add: Option<&str>) -> io::Result<()> {
    let mut keys = lines(path);
    keys.retain(|key| keep(key));
    keys.extend(add.map(str::to_string));
    fs::write(path, keys.join("\n"))
}

pub fn run(folder: &Path, port: u16, at: &[&str]) -> Shown {
    let ourselves = ourselves(folder, "Mac A", DeviceKind::Mac)?;
    let run = Id::random();
    let paired = folder.join("paired");
    let mut host = Some(start(&ourselves, &run, port, &paired)?);
    for line in stdin().lines() {
        let line = line?;
        let words: Vec<&str> = line.split(' ').collect();
        if words[..] == ["on"] {
            host = Some(start(&ourselves, &run, port, &paired)?);
            continue;
        }
        let Some(open) = &host else {
            println!("sharing is off");
            continue;
        };
        match words[..] {
            ["invite", ref extra @ ..] => {
                let addresses = extra.iter().chain(at).map(|text| text.parse::<Address>());
                let invitation = open.invite(addresses.collect::<Result<_, _>>()?)?;
                println!("link {}", *invitation.to_link());
            }
            ["yes", question, key] => {
                let is_in = open.let_in(question.parse()?);
                if is_in {
                    save(&paired, |other| other != key, Some(key))?;
                }
                println!("let in: {is_in}");
            }
            ["no", question] => open.turn_away(question.parse()?),
            ["unpair", key] => {
                open.unpair(&key.parse()?);
                save(&paired, |other| other != key, None)?;
                println!("unpaired");
            }
            ["say", link, size] => {
                let why = "x".repeat(size.parse()?);
                let is_sent = open.send(link.parse()?, &FromHost::NotOpen { thread: 7, why });
                println!("sent: {is_sent}");
            }
            ["off"] => {
                host = None;
                println!("sharing is off");
            }
            _ => println!("not understood"),
        }
    }
    Ok(())
}
