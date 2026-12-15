use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{LazyLock, Mutex, PoisonError};

use windows::Win32::Foundation::{ERROR_ALREADY_EXISTS, ERROR_SUCCESS, WIN32_ERROR};
use windows::Win32::System::Diagnostics::Etw::{
    CONTROLTRACE_HANDLE, CloseTrace, ControlTraceW, EVENT_CONTROL_CODE_ENABLE_PROVIDER,
    EVENT_RECORD, EVENT_TRACE_CONTROL_STOP, EVENT_TRACE_LOGFILEW, EVENT_TRACE_PROPERTIES,
    EVENT_TRACE_REAL_TIME_MODE, EnableTraceEx2, OpenTraceW, PROCESS_TRACE_MODE_EVENT_RECORD,
    PROCESS_TRACE_MODE_REAL_TIME, PROCESSTRACE_HANDLE, ProcessTrace, StartTraceW,
    TRACE_LEVEL_INFORMATION, WNODE_FLAG_TRACED_GUID,
};
use windows::core::{GUID, HSTRING, PWSTR};

use super::Network;

const SESSION: &str = "TaskManager-KernelNetwork";
const PROVIDER: GUID = GUID::from_u128(0x7dd42a49_5329_4832_8dfd_43d979153a88);
const KEYWORD_IPV4: u64 = 0x10;
const KEYWORD_IPV6: u64 = 0x20;
const TRAFFIC_EVENTS: [u16; 8] = [10, 11, 26, 27, 42, 43, 58, 59];
const PAYLOAD_PREFIX: usize = 8;
const QPC_CLOCK: u32 = 1;
const NAME_SPACE: usize = 1024;
const INVALID_PROCESSING: u64 = u64::MAX;

static STATE: Mutex<Network> = Mutex::new(Network::NotElevated);
static STOPPING: AtomicBool = AtomicBool::new(false);
static BYTES: LazyLock<Mutex<HashMap<u32, u64>>> = LazyLock::new(Default::default);

fn set_state(state: Network) {
    *STATE.lock().unwrap_or_else(PoisonError::into_inner) = state;
}

pub fn state() -> Network {
    STATE.lock().unwrap_or_else(PoisonError::into_inner).clone()
}

pub fn take() -> HashMap<u32, u64> {
    std::mem::take(&mut *BYTES.lock().unwrap_or_else(PoisonError::into_inner))
}

pub fn start() {
    set_state(Network::Starting);
    let spawned = std::thread::Builder::new()
        .name("network-trace".into())
        .spawn(run);
    if let Err(e) = spawned {
        set_state(Network::Failed(e.to_string()));
    }
}

pub fn stop() {
    STOPPING.store(true, Ordering::SeqCst);
    control_stop();
}

fn run() {
    let processing = match open() {
        Ok(handle) => handle,
        Err(reason) => {
            set_state(Network::Failed(reason));
            return;
        }
    };
    if STOPPING.load(Ordering::SeqCst) {
        control_stop();
        // SAFETY: the handle came from OpenTraceW and is closed once, here.
        let _ = unsafe { CloseTrace(processing) };
        return;
    }
    set_state(Network::Running);
    // SAFETY: the handle came from OpenTraceW and stays open until CloseTrace below.
    let status = unsafe { ProcessTrace(&[processing], None, None) };
    // SAFETY: the handle is closed once, after processing ends.
    let _ = unsafe { CloseTrace(processing) };
    if !STOPPING.load(Ordering::SeqCst) {
        set_state(Network::Stopped(reason(status)));
    }
}

fn reason(status: WIN32_ERROR) -> String {
    let error = windows::core::Error::from(status.to_hresult());
    sentence(&error.message(), status.0 as i32)
}

fn sentence(message: &str, code: i32) -> String {
    let message = message.trim().trim_end_matches('.');
    let mut chars = message.chars();
    match chars.next() {
        Some(c) => c.to_lowercase().chain(chars).collect(),
        None => format!("error {code:#X}"),
    }
}

fn properties() -> Vec<u64> {
    let fixed = size_of::<EVENT_TRACE_PROPERTIES>();
    let mut buffer = vec![0u64; (fixed + NAME_SPACE).div_ceil(8)];
    let bytes = (buffer.len() * 8) as u32;
    // SAFETY: the buffer is zeroed, 8-byte aligned and larger than EVENT_TRACE_PROPERTIES.
    let p = unsafe { &mut *buffer.as_mut_ptr().cast::<EVENT_TRACE_PROPERTIES>() };
    p.Wnode.BufferSize = bytes;
    p.Wnode.Flags = WNODE_FLAG_TRACED_GUID;
    p.Wnode.ClientContext = QPC_CLOCK;
    p.LogFileMode = EVENT_TRACE_REAL_TIME_MODE;
    p.LoggerNameOffset = fixed as u32;
    buffer
}

fn control_stop() {
    let mut props = properties();
    // SAFETY: `props` is a properties buffer with room for the session name.
    let _ = unsafe {
        ControlTraceW(
            CONTROLTRACE_HANDLE::default(),
            &HSTRING::from(SESSION),
            props.as_mut_ptr().cast(),
            EVENT_TRACE_CONTROL_STOP,
        )
    };
}

fn start_session() -> Result<CONTROLTRACE_HANDLE, WIN32_ERROR> {
    let name = HSTRING::from(SESSION);
    let mut status = ERROR_ALREADY_EXISTS;
    let mut handle = CONTROLTRACE_HANDLE::default();
    for _ in 0..2 {
        let mut props = properties();
        // SAFETY: `props` is a properties buffer with room for the session name.
        status = unsafe { StartTraceW(&mut handle, &name, props.as_mut_ptr().cast()) };
        if status != ERROR_ALREADY_EXISTS {
            break;
        }
        control_stop();
    }
    if status == ERROR_SUCCESS {
        Ok(handle)
    } else {
        Err(status)
    }
}

fn open() -> Result<PROCESSTRACE_HANDLE, String> {
    let session = start_session().map_err(reason)?;
    // SAFETY: the session handle is live and PROVIDER outlives the call.
    let status = unsafe {
        EnableTraceEx2(
            session,
            &PROVIDER,
            EVENT_CONTROL_CODE_ENABLE_PROVIDER.0,
            TRACE_LEVEL_INFORMATION as u8,
            KEYWORD_IPV4 | KEYWORD_IPV6,
            0,
            0,
            None,
        )
    };
    if status != ERROR_SUCCESS {
        control_stop();
        return Err(reason(status));
    }
    let mut name: Vec<u16> = SESSION.encode_utf16().chain([0]).collect();
    let mut logfile = EVENT_TRACE_LOGFILEW {
        LoggerName: PWSTR(name.as_mut_ptr()),
        ..Default::default()
    };
    logfile.Anonymous1.ProcessTraceMode =
        PROCESS_TRACE_MODE_REAL_TIME | PROCESS_TRACE_MODE_EVENT_RECORD;
    logfile.Anonymous2.EventRecordCallback = Some(on_event);
    // SAFETY: `logfile` and the name it points to are valid for the call.
    let processing = unsafe { OpenTraceW(&mut logfile) };
    if processing.Value == INVALID_PROCESSING {
        let error = windows::core::Error::from_thread();
        control_stop();
        return Err(sentence(&error.message(), error.code().0));
    }
    Ok(processing)
}

unsafe extern "system" fn on_event(record: *mut EVENT_RECORD) {
    // SAFETY: ETW passes a valid record for the duration of the callback.
    let Some(r) = (unsafe { record.as_ref() }) else {
        return;
    };
    let header = &r.EventHeader;
    if header.ProviderId != PROVIDER
        || !TRAFFIC_EVENTS.contains(&header.EventDescriptor.Id)
        || usize::from(r.UserDataLength) < PAYLOAD_PREFIX
        || r.UserData.is_null()
    {
        return;
    }
    // SAFETY: UserData holds UserDataLength bytes, checked to be at least PAYLOAD_PREFIX.
    let data = unsafe { std::slice::from_raw_parts(r.UserData.cast::<u8>(), PAYLOAD_PREFIX) };
    let pid = u32::from_le_bytes([data[0], data[1], data[2], data[3]]);
    let size = u32::from_le_bytes([data[4], data[5], data[6], data[7]]);
    *BYTES
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .entry(pid)
        .or_default() += u64::from(size);
}
