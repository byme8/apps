use std::ffi::CStr;

use libc::{c_int, c_void, pid_t};

const LONGEST: usize = 64 * 1024;

pub struct About {
    pub parent: pid_t,
    pub started: u64,
    pub name: String,
}

pub fn about(pid: pid_t) -> Option<About> {
    // SAFETY: the structure holds only integers and byte arrays, for which zero is a value.
    let mut info: libc::proc_bsdinfo = unsafe { std::mem::zeroed() };
    let size = std::mem::size_of_val(&info) as c_int;
    // SAFETY: the pointer is to a structure of `size` bytes, which is what this flavour writes.
    let written = unsafe {
        libc::proc_pidinfo(
            pid,
            libc::PROC_PIDTBSDINFO,
            0,
            (&raw mut info).cast::<c_void>(),
            size,
        )
    };
    if written != size {
        return None;
    }
    // SAFETY: the system ends the name with a zero inside its array.
    let name = unsafe { CStr::from_ptr(info.pbi_comm.as_ptr()) };
    Some(About {
        parent: info.pbi_ppid as pid_t,
        started: info.pbi_start_tvsec * 1000 + info.pbi_start_tvusec / 1000,
        name: name.to_string_lossy().into_owned(),
    })
}

fn raw_arguments(pid: pid_t) -> Option<Vec<u8>> {
    let mut path = [libc::CTL_KERN, libc::KERN_PROCARGS2, pid];
    let mut size = 0usize;
    let mut ask = |buffer: *mut c_void, size: &mut usize| {
        // SAFETY: `path` has 3 entries, and the buffer is null or has room for `size` bytes.
        unsafe {
            libc::sysctl(
                path.as_mut_ptr(),
                path.len() as libc::c_uint,
                buffer,
                size,
                std::ptr::null_mut(),
                0,
            )
        }
    };
    if ask(std::ptr::null_mut(), &mut size) != 0 {
        return None;
    }
    let mut bytes = vec![0u8; size];
    if ask(bytes.as_mut_ptr().cast(), &mut size) != 0 {
        return None;
    }
    bytes.truncate(size);
    Some(bytes)
}

fn parsed(bytes: &[u8]) -> Option<Vec<String>> {
    let (count, rest) = bytes.split_first_chunk::<4>()?;
    let count = usize::try_from(i32::from_ne_bytes(*count)).ok()?;
    let path = rest.iter().position(|byte| *byte == 0)?;
    let padding = rest[path..].iter().position(|byte| *byte != 0)?;
    let arguments = rest[path + padding..].split(|byte| *byte == 0).take(count);
    let shortened = |bytes: &[u8]| {
        let kept = &bytes[..bytes.len().min(LONGEST)];
        String::from_utf8_lossy(kept).into_owned()
    };
    Some(arguments.map(shortened).collect())
}

pub fn arguments(pid: pid_t) -> Vec<String> {
    let bytes = raw_arguments(pid);
    bytes.and_then(|bytes| parsed(&bytes)).unwrap_or_default()
}
