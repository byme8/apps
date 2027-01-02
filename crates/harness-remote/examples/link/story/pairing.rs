use std::net::{Ipv4Addr, TcpListener};
use std::thread;
use std::time::Duration;

use super::{Shown, Stage};
use crate::process::Process;
use crate::strangers;

pub fn slowly_allowed(stage: &mut Stage) -> Shown<Process> {
    stage.title("The phone pairs; the question is answered after 45 s");
    let mut phone = stage.device("Phone")?;
    let link = stage.link("")?;
    phone.say(&format!("pair {link}"))?;
    let asked = stage.asked()?;
    phone.wait("waiting", 5)?;
    let wait = thread::spawn(|| thread::sleep(Duration::from_secs(45)));

    stage.title("Meanwhile strangers, each alone");
    let (clock, port) = (stage.clock, stage.port);
    strangers::http(clock, port)?;
    strangers::plain(clock, port, Some(&[1; 129]))?;
    let slow = strangers::slow(clock, port);
    strangers::plain(clock, port, None)?;
    slow.join().map_err(|_| "panic")?;

    stage.title("A second device pairs beside 40 silent connections and a slow one");
    let slow = strangers::slow(clock, port);
    let silent = strangers::silent(port, 40);
    stage.note(&format!("{} silent connections are open", silent.len()));
    let (tablet, _) = stage.pair("Tablet")?;
    drop(tablet);
    slow.join().map_err(|_| "panic")?;

    stage.title("The first address of a link is silent");
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    let link = stage.link(&listener.local_addr()?.to_string())?;
    let mut other = stage.device("Other")?;
    other.say(&format!("pair {link}"))?;
    let second = stage.host.wait("asks ", 12)?;
    let words: Vec<&str> = second.split(' ').collect();
    stage.host.say(&format!("yes {} {}", words[1], words[2]))?;
    other.wait("live", 5)?;

    wait.join().map_err(|_| "panic")?;
    stage.title("45 s are over: yes for the phone");
    stage.yes(&asked)?;
    phone.wait("live", 2)?;
    Ok(phone)
}

pub fn refused(stage: &mut Stage) -> Shown {
    stage.title("A device is turned away, and a used link");
    let link = stage.link("")?;
    let mut stranger = stage.device("Nobody")?;
    stranger.say(&format!("pair {link}"))?;
    let asked = stage.asked()?;
    stage.host.say(&format!("no {}", asked.question))?;
    stranger.wait("ended, NotLetIn", 5)?;
    stage.host.wait("question", 5)?;
    stranger.say(&format!("pair {link}"))?;
    stranger.wait("ended, LinkRefused", 5)?;
    let is_saved = stage.folder.join("Nobody/host").exists();
    stage.note(&format!("the host is saved by it: {is_saved}"));
    Ok(())
}
