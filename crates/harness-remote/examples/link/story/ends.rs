use std::net::{Ipv4Addr, TcpStream};
use std::thread;
use std::time::Duration;

use harness_remote::seal::{Call, DeviceKey, Invitation, PublicKey};
use harness_remote::wire::DeviceKind;

use super::{Shown, Stage};
use crate::byhand::{ByHand, too_new_host};
use crate::files::{lines, ourselves};
use crate::process::Process;

fn host_key(stage: &Stage) -> Shown<PublicKey> {
    let saved = lines(&stage.folder.join("Phone/host"));
    Ok(saved.first().ok_or("no host is saved")?.parse()?)
}

pub fn versions(stage: &mut Stage) -> Shown {
    stage.title("No common version, from both sides");
    let link: Invitation = stage.link("")?.parse()?;
    let call = Call::pair(&DeviceKey::generate(), &link)?;
    let mut hand = ByHand::call(stage.port, call)?;
    hand.hello(true)?;
    stage.host.wait("outdated", 5)?;
    stage.note(&format!("the newer client hears {}", hand.hears()));
    let newer = ourselves(&stage.folder.join("newer"), "New Mac", DeviceKind::Mac)?;
    let link = too_new_host(newer)?;
    let mut old = stage.device("Old")?;
    old.say(&format!("pair {}", *link.to_link()))?;
    old.wait("ended, Outdated", 5)?;
    Ok(())
}

pub fn races(stage: &mut Stage) -> Shown {
    stage.title("A part of a large message while the Mac asks");
    let link: Invitation = stage.link("")?.parse()?;
    let call = Call::pair(&DeviceKey::generate(), &link)?;
    let mut hand = ByHand::call(stage.port, call)?;
    hand.hello(false)?;
    stage.asked()?;
    hand.start_of_a_large_message()?;
    stage.host.wait("question", 2)?;

    stage.title("Unpaired between the handshake and hello");
    let (tablet, asked) = stage.pair("Hand")?;
    drop(tablet);
    let own = ourselves(&stage.folder.join("Hand"), "Hand", DeviceKind::Android)?;
    let mut hand = ByHand::call(stage.port, Call::known(&own.key, &host_key(stage)?)?)?;
    stage.host.say(&format!("unpair {}", asked.key))?;
    stage.host.wait("unpaired", 5)?;
    stage.host.forget();
    hand.hello(false)?;
    stage.note(&format!("after hello it hears {}", hand.hears()));
    thread::sleep(Duration::from_millis(300));
    let is_in = stage.host.has_said("entered");
    stage.note(&format!("the Mac let it in: {is_in}"));
    if is_in {
        return Err("an unpaired device got in".into());
    }
    Ok(())
}

pub fn unpaired(stage: &mut Stage, mut phone: Process) -> Shown {
    stage.title("Unpaired while live, and while it is away");
    let (tablet, asked) = stage.pair("Watch")?;
    stage.host.say(&format!("unpair {}", asked.key))?;
    tablet.wait("ended, Unpaired", 5)?;
    let own = ourselves(&stage.folder.join("Phone"), "Phone", DeviceKind::Android)?;
    phone.end();
    let key = own.key.public();
    stage.host.say(&format!("unpair {key}"))?;
    let mut phone = stage.device("Phone")?;
    phone.say("known")?;
    phone.wait("ended, Unpaired", 5)?;
    Ok(())
}

pub fn sharing_off(stage: &mut Stage) -> Shown {
    stage.title("Sharing off ends a live link, a question, a handshake and the port");
    let (live, _) = stage.pair("Desk")?;
    let used: Invitation = stage.link("")?.parse()?;
    let call = Call::pair(&DeviceKey::generate(), &used)?;
    let mut half = ByHand::call(stage.port, call)?;
    let link = stage.link("")?;
    let mut asking = stage.device("Nobody")?;
    asking.say(&format!("pair {link}"))?;
    stage.asked()?;
    let unused = stage.link("")?;
    stage.host.say("off")?;
    stage.host.wait("sharing is off", 5)?;
    let refused = TcpStream::connect((Ipv4Addr::LOCALHOST, stage.port)).is_err();
    stage.note(&format!("the port refuses right after: {refused}"));
    let is_said = half.hello(false).is_ok();
    stage.note(&format!(
        "half a handshake, hello is written: {is_said}, hears {}",
        half.hears()
    ));
    live.wait("offline", 2)?;
    stage.host.say("on")?;
    stage.host.wait("sharing with", 5)?;
    live.wait("live", 35)?;
    let mut nobody = stage.device("Nobody 2")?;
    nobody.say(&format!("pair {unused}"))?;
    nobody.wait("ended, LinkRefused", 5)?;
    asking.wait("ended, NotLetIn", 70)?;
    Ok(())
}
