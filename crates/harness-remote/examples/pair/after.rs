use harness_remote::seal::MAX_MESSAGE;
use harness_remote::wire::{self, Act, FromClient, FromHost, Id, Row, RowChange, Versions};

use super::{Linked, Shown, name};

pub fn show_sizes(linked: &mut Linked, again: &mut Linked) -> Shown {
    println!("8. Sizes and changed frames");
    let large: Vec<u8> = (0..5_000_000u32).map(|n| n as u8).collect();
    let frames = linked.host.seal(&large)?;
    let longest = frames.iter().map(Vec::len).max();
    let mut arrived = None;
    for frame in &frames {
        arrived = linked.client.open(frame)?;
    }
    let is_same = arrived.as_deref() == Some(&large[..]);
    println!(
        "   5 MB in {} frames, longest {longest:?}, same: {is_same}",
        frames.len()
    );
    let too_large = linked.host.seal(&vec![0; MAX_MESSAGE + 1]).err();
    println!(
        "   over 64 MB: {:?}, broken: {}",
        too_large,
        linked.host.is_broken()
    );
    let mut frames = linked.host.seal(b"changed on the way")?;
    frames[0][3] ^= 1;
    println!("   one bit changed: {:?}", linked.client.open(&frames[0]));
    frames[0][3] ^= 1;
    println!(
        "   the right frame after it: {:?}",
        linked.client.open(&frames[0])
    );
    let frames = again.client.seal(b"once")?;
    let once = again
        .host
        .open(&frames[0])?
        .map_or(0, |message| message.len());
    let twice = again.host.open(&frames[0]);
    println!("   a frame: {once} bytes, a second time: {twice:?}");
    Ok(())
}

pub fn show_later_versions() -> Shown {
    println!("9. What a newer version sends");
    let message = br#"{"kind":"board","cards":[{"a":1}]}"#;
    println!("   unknown message: {:?}", wire::read::<FromHost>(message)?);
    let message = br#"{"kind":"changed","thread":7,"changes":[{"kind":"glow","at":{"x":1}},
        {"kind":"entry","entry":{"key":3,"row":{"kind":"film","length":9}}},
        {"kind":"entry","entry":{"key":4,"row":{"kind":"tool","tool":"paint","title":"Draw",
        "outcome":"dried","colour":"red"}}}]}"#;
    if let FromHost::Changed { changes, .. } = wire::read(message)? {
        for change in &changes {
            println!("   {change:?}");
        }
        let is_kept =
            matches!(&changes[1], RowChange::Entry { entry } if entry.row == Row::Unknown);
        println!("   the unknown row keeps its place: {is_kept}");
    }
    let id = Id::random();
    let act = format!(
        r#"{{"kind":"act","id":"{}","act":{{"kind":"paint"}}}}"#,
        id.as_str()
    );
    let read = wire::read::<FromClient>(act.as_bytes())?;
    let is_kept = read
        == FromClient::Act {
            id,
            act: Act::Unknown,
        };
    println!("   an unknown act keeps its id: {is_kept}");
    let newer = Versions {
        oldest: 2,
        newest: 3,
    };
    if let Err(outdated) = Versions::OURS.agree(newer) {
        println!(
            "   {}",
            outdated.sentence(&name("Phone"), &name("Mac\u{202e} A\n"))
        );
    }
    Ok(())
}
