use std::os::windows::process::CommandExt;
use std::process::Command;

use windows::Win32::Foundation::{
    CloseHandle, ERROR_ACCESS_DENIED, ERROR_INVALID_PARAMETER, FILETIME, HANDLE, STILL_ACTIVE,
};
use windows::Win32::System::Threading::{
    GetExitCodeProcess, GetProcessTimes, OpenProcess, PROCESS_ACCESS_RIGHTS,
    PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_TERMINATE, TerminateProcess,
};
use windows::core::Error;

use super::{Failure, Outcome, sentence_part};
use crate::sample::Identity;

const EXIT_CODE: u32 = 1;

fn from_error(e: &Error) -> Failure {
    if e.code() == ERROR_ACCESS_DENIED.to_hresult() {
        Failure::AccessDenied
    } else {
        Failure::Other(sentence_part(&e.message()))
    }
}

struct Handle(HANDLE);

impl Drop for Handle {
    fn drop(&mut self) {
        // SAFETY: the handle came from OpenProcess and is closed once, here.
        let _ = unsafe { CloseHandle(self.0) };
    }
}

fn open(access: PROCESS_ACCESS_RIGHTS, pid: u32) -> Result<Handle, Error> {
    // SAFETY: OpenProcess has no memory preconditions; `Handle` closes the result.
    unsafe { OpenProcess(access, false, pid) }.map(Handle)
}

fn created(h: &Handle) -> Result<u64, Error> {
    let mut times = [FILETIME::default(); 4];
    let [c, e, k, u] = &mut times;
    // SAFETY: the four out-pointers are valid FILETIMEs for the call.
    unsafe { GetProcessTimes(h.0, c, e, k, u) }?;
    Ok((u64::from(times[0].dwHighDateTime) << 32) | u64::from(times[0].dwLowDateTime))
}

fn running(h: &Handle) -> Result<bool, Error> {
    let mut code = 0u32;
    // SAFETY: `code` is a valid out-pointer for the call.
    unsafe { GetExitCodeProcess(h.0, &mut code) }?;
    Ok(code == STILL_ACTIVE.0 as u32)
}

fn gone_or(pid: u32, start: u64, failure: Failure) -> Outcome {
    let h = match open(PROCESS_QUERY_LIMITED_INFORMATION, pid) {
        Ok(h) => h,
        Err(e) if e.code() == ERROR_INVALID_PARAMETER.to_hresult() => return Outcome::Gone,
        Err(_) => return Outcome::Failed(failure),
    };
    match created(&h).and_then(|t| Ok(t != start || !running(&h)?)) {
        Ok(true) => Outcome::Gone,
        Ok(false) => Outcome::Failed(failure),
        Err(e) => Outcome::Failed(from_error(&e)),
    }
}

pub fn end(id: Identity) -> Outcome {
    if id.pid == 0 {
        return Outcome::Failed(Failure::AccessDenied);
    }
    let h = match open(
        PROCESS_TERMINATE | PROCESS_QUERY_LIMITED_INFORMATION,
        id.pid,
    ) {
        Ok(h) => h,
        Err(e) if e.code() == ERROR_INVALID_PARAMETER.to_hresult() => return Outcome::Gone,
        Err(e) => return gone_or(id.pid, id.start, from_error(&e)),
    };
    match created(&h) {
        Err(e) => return Outcome::Failed(from_error(&e)),
        Ok(t) if t != id.start => return Outcome::Gone,
        Ok(_) => {}
    }
    match running(&h) {
        Err(e) => return Outcome::Failed(from_error(&e)),
        Ok(false) => return Outcome::Gone,
        Ok(true) => {}
    }
    // SAFETY: `h` is a live process handle opened with PROCESS_TERMINATE.
    match unsafe { TerminateProcess(h.0, EXIT_CODE) } {
        Ok(()) => Outcome::Ended,
        Err(_) if matches!(running(&h), Ok(false)) => Outcome::Gone,
        Err(e) => Outcome::Failed(from_error(&e)),
    }
}

pub fn open_location(path: &str) -> Result<(), String> {
    Command::new("explorer.exe")
        .raw_arg(format!("/select,\"{path}\""))
        .spawn()
        .map(drop)
        .map_err(|e| sentence_part(&e.to_string()))
}
