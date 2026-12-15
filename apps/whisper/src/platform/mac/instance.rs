use std::io::Write;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;

use objc2::rc::Retained;
use objc2::runtime::NSObject;
use objc2::{AllocAnyThread, DefinedClass, define_class, msg_send, sel};
use objc2_foundation::{NSAppleEventDescriptor, NSAppleEventManager};

const CORE_EVENT_CLASS: u32 = u32::from_be_bytes(*b"aevt");
const REOPEN_APPLICATION: u32 = u32::from_be_bytes(*b"rapp");

define_class!(
    #[unsafe(super(NSObject))]
    #[name = "NoBSWhisperReopenHandler"]
    #[ivars = flume::Sender<()>]
    struct ReopenHandler;

    impl ReopenHandler {
        // SAFETY: the selector matches NSAppleEventManager's handler signature and both arguments are only ignored.
        #[unsafe(method(handleReopen:withReplyEvent:))]
        fn handle_reopen(
            &self,
            _event: *mut NSAppleEventDescriptor,
            _reply: *mut NSAppleEventDescriptor,
        ) {
            let _ = self.ivars().send(());
        }
    }
);

pub fn forward_reopen(sender: flume::Sender<()>) {
    let handler = ReopenHandler::alloc().set_ivars(sender);
    // SAFETY: NSObject's init on a freshly allocated subclass instance with its ivars set.
    let handler: Retained<ReopenHandler> = unsafe { msg_send![super(handler), init] };
    let manager = NSAppleEventManager::sharedAppleEventManager();
    // SAFETY: the handler responds to the selector and is leaked below, so it outlives the registration.
    let _: () = unsafe {
        msg_send![
            &*manager,
            setEventHandler: &*handler,
            andSelector: sel!(handleReopen:withReplyEvent:),
            forEventClass: CORE_EVENT_CLASS,
            andEventID: REOPEN_APPLICATION
        ]
    };
    std::mem::forget(handler);
}

pub enum Claim {
    First(flume::Receiver<()>),
    Second,
}

fn socket_path() -> PathBuf {
    crate::settings::config_dir().join("instance.sock")
}

pub fn claim() -> Claim {
    let path = socket_path();
    if let Ok(mut stream) = UnixStream::connect(&path) {
        let _ = stream.write_all(&[1]);
        return Claim::Second;
    }
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::remove_file(&path);
    let Ok(listener) = UnixListener::bind(&path) else {
        return Claim::First(flume::unbounded().1);
    };
    let (tx, rx) = flume::unbounded();
    let spawned = std::thread::Builder::new()
        .name("instance".into())
        .spawn(move || {
            for stream in listener.incoming() {
                if stream.is_ok() && tx.send(()).is_err() {
                    break;
                }
            }
        });
    match spawned {
        Ok(_) => Claim::First(rx),
        Err(_) => Claim::First(flume::unbounded().1),
    }
}
