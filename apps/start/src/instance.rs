use windows::Win32::Foundation::{
    CloseHandle, ERROR_ACCESS_DENIED, ERROR_ALREADY_EXISTS, ERROR_INVALID_HANDLE, GetLastError,
    HANDLE, INVALID_HANDLE_VALUE, WAIT_OBJECT_0,
};
use windows::Win32::Security::{
    GetLengthSid, GetTokenInformation, TOKEN_QUERY, TOKEN_USER, TokenUser,
};
use windows::Win32::System::Memory::{
    CreateFileMappingW, FILE_MAP_READ, FILE_MAP_WRITE, MapViewOfFile, OpenFileMappingW,
    PAGE_READWRITE, UnmapViewOfFile,
};
use windows::Win32::System::Threading::{
    CreateEventW, EVENT_MODIFY_STATE, GetCurrentProcess, GetCurrentProcessId, INFINITE, OpenEventW,
    OpenProcessToken, SetEvent, WaitForSingleObject,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AllowSetForegroundWindow, MB_ICONERROR, MB_OK, MessageBoxW,
};
use windows::core::{HSTRING, w};

pub enum Claim {
    First(flume::Receiver<()>),
    Second,
}

pub fn claim() -> Claim {
    let capture = if crate::launcher_boot::isolated() {
        ".Capture"
    } else {
        ""
    };
    let base = format!("Local\\NoBS.Start{capture}.{:016x}", user_hash());
    let event_name = HSTRING::from(format!("{base}.OpenSettings"));
    let pid_name = HSTRING::from(format!("{base}.Pid"));
    // SAFETY: the name outlives the call; no security attributes are passed.
    let created = unsafe { CreateEventW(None, false, false, &event_name) };
    let event = match created {
        Ok(event) => event,
        Err(e) if e.code() == ERROR_INVALID_HANDLE.to_hresult() => {
            // SAFETY: both strings are static, NUL-terminated wide strings.
            unsafe {
                MessageBoxW(
                    None,
                    w!(
                        "Another program holds the name NoBS Start uses to detect a running copy, so Start cannot run."
                    ),
                    w!("NoBS Start"),
                    MB_OK | MB_ICONERROR,
                )
            };
            return Claim::Second;
        }
        Err(e) if e.code() == ERROR_ACCESS_DENIED.to_hresult() => {
            // SAFETY: the name outlives the call; the handle is closed exactly once.
            unsafe {
                if let Ok(event) = OpenEventW(EVENT_MODIFY_STATE, false, &event_name) {
                    if let Some(pid) = read_pid(&pid_name) {
                        let _ = AllowSetForegroundWindow(pid);
                    }
                    let _ = SetEvent(event);
                    let _ = CloseHandle(event);
                }
            }
            return Claim::Second;
        }
        Err(_) => return Claim::First(flume::unbounded().1),
    };
    // SAFETY: called right after CreateEventW on the same thread, so it reports that call.
    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        // SAFETY: `event` is a live handle owned here and closed exactly once.
        unsafe {
            if let Some(pid) = read_pid(&pid_name) {
                let _ = AllowSetForegroundWindow(pid);
            }
            let _ = SetEvent(event);
            let _ = CloseHandle(event);
        }
        return Claim::Second;
    }
    write_pid(&pid_name);
    let (tx, rx) = flume::unbounded();
    let raw = event.0 as usize;
    let spawned = std::thread::Builder::new()
        .name("instance".into())
        .spawn(move || {
            let event = HANDLE(raw as *mut _);
            // SAFETY: the handle is never closed, so it stays valid for the life of the process.
            while unsafe { WaitForSingleObject(event, INFINITE) } == WAIT_OBJECT_0 {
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

fn write_pid(name: &HSTRING) {
    let size = size_of::<u32>() as u32;
    // SAFETY: a pagefile-backed mapping of `size` bytes; its handle is kept open for the life of
    // the process so the name stays claimed, and the view is unmapped after the single write.
    unsafe {
        let Ok(mapping) =
            CreateFileMappingW(INVALID_HANDLE_VALUE, None, PAGE_READWRITE, 0, size, name)
        else {
            return;
        };
        let view = MapViewOfFile(mapping, FILE_MAP_WRITE, 0, 0, size as usize);
        if view.Value.is_null() {
            return;
        }
        view.Value.cast::<u32>().write(GetCurrentProcessId());
        let _ = UnmapViewOfFile(view);
    }
}

fn read_pid(name: &HSTRING) -> Option<u32> {
    let size = size_of::<u32>();
    // SAFETY: the mapping was created with room for a u32; the view and handle are released here.
    unsafe {
        let mapping = OpenFileMappingW(FILE_MAP_READ.0, false, name).ok()?;
        let view = MapViewOfFile(mapping, FILE_MAP_READ, 0, 0, size);
        let pid = (!view.Value.is_null()).then(|| view.Value.cast::<u32>().read());
        if pid.is_some() {
            let _ = UnmapViewOfFile(view);
        }
        let _ = CloseHandle(mapping);
        pid.filter(|&p| p != 0)
    }
}

fn user_hash() -> u64 {
    let sid =
        user_sid().unwrap_or_else(|| std::env::var("USERNAME").unwrap_or_default().into_bytes());
    sid.iter().fold(0xcbf2_9ce4_8422_2325, |h, &b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    })
}

fn user_sid() -> Option<Vec<u8>> {
    let mut token = HANDLE::default();
    // SAFETY: the pseudo process handle needs no closing; `token` is closed below.
    unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) }.ok()?;
    let mut len = 0u32;
    // SAFETY: a size query with no buffer; it fails with the needed length in `len`.
    let _ = unsafe { GetTokenInformation(token, TokenUser, None, 0, &mut len) };
    let mut buf = vec![0u64; (len as usize).div_ceil(8)];
    // SAFETY: `buf` is 8-byte aligned and at least `len` bytes long.
    let ok = unsafe {
        GetTokenInformation(
            token,
            TokenUser,
            Some(buf.as_mut_ptr().cast()),
            len,
            &mut len,
        )
    };
    // SAFETY: `token` was opened above and is closed exactly once.
    let _ = unsafe { CloseHandle(token) };
    ok.ok()?;
    // SAFETY: on success `buf` starts with a TOKEN_USER whose SID points inside `buf`.
    unsafe {
        let user = &*buf.as_ptr().cast::<TOKEN_USER>();
        let sid = user.User.Sid;
        let n = GetLengthSid(sid) as usize;
        Some(std::slice::from_raw_parts(sid.0.cast::<u8>(), n).to_vec())
    }
}
