mod after;

use std::error::Error;
use std::time::{Duration, Instant, SystemTime};

use harness_remote::seal::{
    Address, Answer, Call, Caller, DeviceKey, Invitation, Invitations, Moment, NotLinked,
    PublicKey, Refused, Session, answer,
};
use harness_remote::wire::{
    self, DeviceKind, DeviceName, FromClient, FromHost, Hello, Id, Versions, Welcome,
};

type Shown<T = ()> = Result<T, Box<dyn Error>>;

struct Host {
    key: DeviceKey,
    invitations: Invitations,
    paired: Vec<PublicKey>,
    now: Moment,
}

struct Linked {
    client: Session,
    host: Session,
}

fn name(text: &str) -> DeviceName {
    DeviceName::from(text.to_string())
}

fn hello() -> FromClient {
    FromClient::Hello(Hello {
        versions: Versions::OURS,
        name: name("Phone"),
        device: DeviceKind::Android,
    })
}

fn welcome() -> FromHost {
    FromHost::Welcome(Welcome {
        versions: Versions::OURS,
        run: Id::random(),
        name: name("Mac A"),
        device: DeviceKind::Mac,
    })
}

fn is_sealed(text: &str, frame: &[u8]) -> bool {
    !frame
        .windows(text.len())
        .any(|part| part == text.as_bytes())
}

impl Host {
    fn answer(&mut self, first: &[u8]) -> Result<Answer, Refused> {
        let paired = &self.paired;
        let is_paired = |key: &PublicKey| paired.contains(key);
        answer(&self.key, first, &mut self.invitations, self.now, is_paired)
    }

    fn invite(&mut self) -> Shown<Invitation> {
        let addresses = vec![
            "192.168.1.20:47100".parse::<Address>()?,
            "[fe80::1%en0]:47100".parse()?,
        ];
        let made = self.invitations.open(&self.key, addresses, self.now)?;
        Ok(made.to_link().parse()?)
    }

    fn link(&mut self, call: Call, unpair_between: bool) -> Shown<Linked> {
        let (reply, unproven) = match self.answer(call.first_frame())? {
            Answer::Unproven { reply, unproven } => (reply, unproven),
            Answer::Unpaired { reply } => {
                let heard = call.finish(&reply).err();
                return Err(heard.map_or("no answer".into(), Into::into));
            }
        };
        let mut client = call.finish(&reply)?;
        let frames = client.seal(&wire::write(&hello())?)?;
        assert!(is_sealed("Phone", &frames[0]));
        if unpair_between {
            self.paired.clear();
        }
        let paired = &self.paired;
        let may_enter = |caller: &Caller| caller.is_new || paired.contains(&caller.key);
        let (mut host, caller, message) =
            unproven.prove(&frames[0], &self.invitations, may_enter)?;
        let FromClient::Hello(hello) = wire::read(&message)? else {
            return Err("no hello".into());
        };
        if caller.is_new {
            self.paired.push(caller.key);
        }
        println!(
            "   host: {:?} says hello, new: {}",
            hello.name.as_str(),
            caller.is_new
        );
        for frame in host.seal(&wire::write(&welcome())?)? {
            if let Some(message) = client.open(&frame)?
                && let FromHost::Welcome(welcome) = wire::read(&message)?
            {
                println!("   client: {:?} says welcome", welcome.name.as_str());
            }
        }
        Ok(Linked { client, host })
    }

    fn show_refusal(&mut self, case: &str, first: &[u8]) {
        let answered = match self.answer(first) {
            Ok(Answer::Unproven { .. }) => "LET IN".to_string(),
            Ok(Answer::Unpaired { .. }) => "unpaired".to_string(),
            Err(refused) => format!("{refused}, 0 bytes sent"),
        };
        println!("   {case:<34} sent {} bytes -> {answered}", first.len());
    }
}

fn later(minutes: u64, is_steady_still: bool) -> Moment {
    let by = Duration::from_secs(minutes * 60);
    let steady = if is_steady_still { Duration::ZERO } else { by };
    Moment::of(Instant::now() + steady, SystemTime::now() + by)
}

fn show_refusals(host: &mut Host, phone: &DeviceKey, used: &Invitation) -> Shown {
    println!("3. Secrets that do not count");
    let good = host.invite()?;
    let stranger = DeviceKey::generate();
    let mut other = Invitations::default();
    let wrong = other.open(&host.key, Vec::new(), host.now)?;
    host.show_refusal("wrong", Call::pair(&stranger, &wrong)?.first_frame());
    host.show_refusal("used", Call::pair(&stranger, used)?.first_frame());
    host.now = later(10, false);
    host.show_refusal("expired", Call::pair(&stranger, &good)?.first_frame());
    host.now = later(10, true);
    let asleep = Call::pair(&stranger, &good)?;
    host.show_refusal("expired while the Mac slept", asleep.first_frame());
    host.now = Moment::now();
    host.invitations.withdraw();
    host.show_refusal("withdrawn", Call::pair(&stranger, &good)?.first_frame());
    host.show_refusal("not Noise at all", b"GET / HTTP/1.1\r\n\r\n");
    host.show_refusal("129 bytes of nothing", &[1; 129]);

    println!("4. A wrong secret does not use up the open one");
    let good = host.invite()?;
    host.show_refusal("wrong", Call::pair(&stranger, &wrong)?.first_frame());
    let call = Call::pair(phone, &good)?;
    let first = call.first_frame().to_vec();
    host.link(call, false)?;
    host.show_refusal("the same first frame again", &first);

    println!("5. Withdrawn while a device is pairing");
    let good = host.invite()?;
    let call = Call::pair(&stranger, &good)?;
    if let Answer::Unproven { reply, unproven } = host.answer(call.first_frame())? {
        let mut client = call.finish(&reply)?;
        let frames = client.seal(&wire::write(&hello())?)?;
        host.invitations.withdraw();
        let entered = unproven.prove(&frames[0], &host.invitations, |_| true);
        println!(
            "   {}",
            entered.err().map_or("LET IN".into(), |e| e.to_string())
        );
    }
    Ok(())
}

fn show_keys(host: &mut Host, phone: &DeviceKey) -> Shown {
    println!("6. Keys");
    let stranger = DeviceKey::generate();
    let strange = host.link(Call::known(&stranger, &host.key.public())?, false);
    println!(
        "   not paired: the client hears {:?}",
        strange.err().map(|e| e.to_string())
    );
    let other = Call::known(phone, &stranger.public())?;
    host.show_refusal("a call for another host", other.first_frame());
    let call = Call::known(phone, &host.key.public())?;
    let forged = call.finish(&[2; 49]).err() == Some(NotLinked::Refused);
    println!("   a forged \"unpaired\" is not believed: {forged}");
    let itself = Call::known(&host.key, &host.key.public()).is_err();
    println!("   a device does not call itself: {itself}");
    let mut alias = [0; 32];
    alias[31] = 0x80;
    let weak = PublicKey::from_bytes(&[0; 32]).is_err() && PublicKey::from_bytes(&alias).is_err();
    println!("   keys that anybody owns are refused: {weak}");

    println!("7. Unpaired between handshake and first message");
    let call = Call::known(phone, &host.key.public())?;
    let outrun = host.link(call, true).err();
    println!("   {:?}", outrun.map(|e| e.to_string()));
    Ok(())
}

fn main() -> Shown {
    let phone = DeviceKey::generate();
    let mut host = Host {
        key: DeviceKey::generate(),
        invitations: Invitations::default(),
        paired: Vec::new(),
        now: Moment::now(),
    };
    println!("1. Pair");
    let invitation = host.invite()?;
    let link = invitation.to_link();
    let shown = link.split("&secret=").next().unwrap_or_default();
    println!("   link of {} characters: {shown}&secret=...", link.len());
    println!("   as debug text: {:?}", invitation);
    host.link(Call::pair(&phone, &invitation)?, false)?;

    println!("2. Come back by key");
    let again = DeviceKey::from_private(phone.private_to_store());
    let mut linked = host.link(Call::known(&again, &host.key.public())?, false)?;

    let mut second = host.link(Call::known(&again, &host.key.public())?, false)?;

    show_refusals(&mut host, &phone, &invitation)?;
    show_keys(&mut host, &phone)?;
    after::show_sizes(&mut linked, &mut second)?;
    after::show_later_versions()
}
