use std::fs;
use std::io::stdin;
use std::path::Path;
use std::sync::Arc;

use harness_remote::link::{Client, ClientEvent, Target};
use harness_remote::seal::{Invitation, PublicKey};
use harness_remote::wire::{self, Act, DeviceKind, FromClient, FromHost, Id};

use super::files::{lines, ourselves};
use super::talk::Talk;
use super::{Shown, facts};

fn told(event: ClientEvent, host: &PublicKey, saved: &Path, talk: &Talk) {
    match event {
        ClientEvent::Connecting => println!("connecting"),
        ClientEvent::Waiting { digits } => println!("waiting, digits {digits}"),
        ClientEvent::Live { welcome, address } => {
            let is_saved = fs::write(saved, format!("{host}\n{address}")).is_ok();
            let name = welcome.name.as_str();
            println!("live with {name:?} at {address}, saved: {is_saved}");
            println!("  run {}", welcome.run.as_str());
        }
        ClientEvent::Said(FromHost::List(list)) => facts::print(&list),
        ClientEvent::Said(message) => talk.hear(message),
        ClientEvent::Offline => println!("offline"),
        ClientEvent::Ended(end) => println!("ended, {end:?}: {end}"),
    }
}

fn send(id: Id, thread: &str, words: &[&str]) -> Shown<Option<FromClient>> {
    println!("act {}", id.as_str());
    let act = Act::Send {
        thread: thread.parse()?,
        text: words.join(" ").replace("\\n", "\n"),
    };
    Ok(Some(FromClient::Act { id, act }))
}

fn message(words: &[&str], talk: &Talk) -> Shown<Option<FromClient>> {
    Ok(Some(match *words {
        ["list"] => FromClient::WatchList {},
        ["open", thread] => FromClient::Open {
            thread: thread.parse()?,
        },
        ["leave"] => FromClient::Leave {},
        ["looking", yes] => FromClient::Looking {
            is_looking: yes == "yes",
        },
        ["send", thread, ref words @ ..] => return send(Id::random(), thread, words),
        ["as", id, thread, ref words @ ..] => {
            return send(Id::try_from(id.to_string())?, thread, words);
        }
        ["long", thread, bytes] => {
            let text = "x".repeat(bytes.parse()?);
            return send(Id::random(), thread, &[text.as_str()]);
        }
        ["older"] => match talk.first() {
            Some((thread, before)) => FromClient::Older { thread, before },
            None => return Ok(None),
        },
        ["older", thread, before] => FromClient::Older {
            thread: thread.parse()?,
            before: before.parse()?,
        },
        _ => return Ok(None),
    }))
}

pub fn run(folder: &Path, name: &str) -> Shown {
    let ourselves = ourselves(folder, name, DeviceKind::Android)?;
    let saved = folder.join("host");
    let talk = Arc::new(Talk::new());
    let mut client: Option<Client> = None;
    for line in stdin().lines() {
        let line = line?;
        match line.split(' ').collect::<Vec<_>>()[..] {
            ["pair", link] => {
                let invitation: Invitation = link.parse()?;
                let (host, saved) = (invitation.host(), saved.clone());
                let talk = talk.clone();
                let tell = move |event| told(event, &host, &saved, &talk);
                let target = Target::Pair(invitation);
                client = Some(Client::start(ourselves.clone(), target, tell)?);
            }
            ["known"] => {
                let known = lines(&saved);
                let (host, at) = known.split_first().ok_or("no host is saved")?;
                let host: PublicKey = host.parse()?;
                let addresses = at.iter().map(|text| text.parse());
                let addresses = addresses.collect::<Result<_, _>>()?;
                let saved = saved.clone();
                let talk = talk.clone();
                let tell = move |event| told(event, &host, &saved, &talk);
                let target = Target::Known { host, addresses };
                client = Some(Client::start(ourselves.clone(), target, tell)?);
            }
            ["reads", ref json @ ..] => {
                let message: FromClient = wire::read(json.join(" ").as_bytes())?;
                println!("reads {message:?}");
            }
            ["whole"] => talk.print_whole(),
            ["now"] => client.iter().for_each(Client::try_now),
            ref words => {
                let Some(message) = message(words, &talk)? else {
                    println!("not understood");
                    continue;
                };
                let is_sent = client.as_ref().is_some_and(|client| client.send(&message));
                println!("sent: {is_sent}");
            }
        }
    }
    Ok(())
}
