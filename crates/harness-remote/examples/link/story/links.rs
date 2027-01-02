use std::thread;
use std::time::Duration;

use super::{Shown, Stage, digits_in, start_host};
use crate::process::Process;

pub fn cut(stage: &mut Stage, phone: &mut Process) -> Shown {
    stage.title("Large messages, then the connection is cut");
    phone.forget();
    phone.say("open 7")?;
    let heard = stage.host.wait("heard from", 5)?;
    let link = heard.trim_start_matches("heard from ").split(':').next();
    let link = link.ok_or("no number")?.to_string();
    stage.host.say(&format!("say {link} 5000000"))?;
    phone.wait("thread 7 is not open: x", 20)?;
    stage.proxy.cut();
    phone.wait("offline", 2)?;
    phone.wait("live", 5)?;
    stage.host.say(&format!("say {link} 1"))?;
    stage.host.wait("sent: false", 5)?;
    let (length, is_seen) = stage.proxy.has_passed("Phone");
    stage.note(&format!(
        "{length} bytes went by, the name \"Phone\" can be read in them: {is_seen}"
    ));
    Ok(())
}

pub fn stalled_and_not_answered(stage: &mut Stage, phone: &Process) -> Shown {
    stage.title("A question is not answered for 60 s, a late yes changes nothing");
    let link = stage.link("")?;
    let mut nobody = stage.device("Nobody")?;
    nobody.say(&format!("pair {link}"))?;
    let asked = stage.asked()?;
    nobody.wait("ended, NotLetIn", 62)?;
    stage.yes(&asked)?;
    stage.host.wait("let in: false", 5)?;

    stage.title("The connection is open, but nothing passes");
    phone.forget();
    stage.proxy.stall(true);
    phone.wait("offline", 42)?;
    stage.proxy.stall(false);
    phone.wait("live", 35)?;
    Ok(())
}

pub fn broken_while_asking(stage: &mut Stage) -> Shown {
    stage.title("The way breaks while the Mac asks; yes is said before it notices");
    let link = stage.link("")?;
    let mut late = stage.device("Late")?;
    late.say(&format!("pair {link}"))?;
    let asked = stage.asked()?;
    let digits = digits_in(&late.wait("waiting", 5)?)?;
    stage.same(&digits, &asked)?;
    stage.proxy.stall(true);
    stage.yes(&asked)?;
    stage.host.wait("let in: true", 5)?;
    thread::sleep(Duration::from_secs(1));
    stage.proxy.cut();
    stage.proxy.stall(false);
    late.wait("live", 10)?;
    Ok(())
}

pub fn killed(stage: &mut Stage, phone: &Process) -> Shown {
    stage.title("The Mac's process is killed and starts again after 3 s");
    phone.forget();
    let (clock, port) = (stage.clock, stage.port);
    let next = |stage: &Stage| start_host(clock, &stage.folder, port, &stage.proxy);
    stage.host.end();
    stage.note("killed");
    phone.wait("offline", 2)?;
    thread::sleep(Duration::from_secs(3));
    stage.host = next(stage)?;
    phone.wait("live", 10)?;
    Ok(())
}
