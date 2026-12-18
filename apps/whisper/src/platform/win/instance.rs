use windows::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError, HANDLE};
use windows::Win32::System::Threading::{
    CreateEventW, CreateMutexW, INFINITE, SetEvent, WaitForSingleObject,
};
use windows::core::w;

pub enum Claim {
    First(flume::Receiver<()>),
    Second,
}

struct Event(HANDLE);

// SAFETY: an event handle is a kernel object handle usable from any thread.
unsafe impl Send for Event {}

pub fn claim() -> Claim {
    // SAFETY: both objects are named, process-lifetime handles that are intentionally never
    // closed, so the name stays claimed until the process exits.
    let (mutex, already, event) = unsafe {
        let mutex = CreateMutexW(None, false, w!("Local\\awhisper-instance"));
        let already = GetLastError() == ERROR_ALREADY_EXISTS;
        let event = CreateEventW(None, false, false, w!("Local\\awhisper-reopen"));
        (mutex, already, event)
    };
    let Ok(event) = event else {
        return Claim::First(flume::unbounded().1);
    };
    if mutex.is_ok() && already {
        // SAFETY: `event` is a valid event handle.
        let _ = unsafe { SetEvent(event) };
        return Claim::Second;
    }
    let (tx, rx) = flume::unbounded();
    let event = Event(event);
    let spawned = std::thread::Builder::new()
        .name("instance".into())
        .spawn(move || {
            let event = event;
            // SAFETY: `event` stays open for the life of the process.
            while unsafe { WaitForSingleObject(event.0, INFINITE) }.0 == 0 {
                if tx.send(()).is_err() {
                    break;
                }
            }
        });
    match spawned {
        Ok(_) => Claim::First(rx),
        Err(_) => Claim::First(flume::unbounded().1),
    }
}
