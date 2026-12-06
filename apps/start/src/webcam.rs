use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;

use windows::Win32::Foundation::E_ACCESSDENIED;
use windows::Win32::Media::MediaFoundation::{
    IMFActivate, IMFAttributes, MF_DEVSOURCE_ATTRIBUTE_FRIENDLY_NAME,
    MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE, MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_GUID,
    MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_SYMBOLIC_LINK, MF_VERSION, MFCreateAttributes,
    MFEnumDeviceSources, MFSTARTUP_FULL, MFShutdown, MFStartup,
};
use windows::Win32::System::Com::{
    COINIT_MULTITHREADED, CoInitializeEx, CoTaskMemFree, CoUninitialize,
};
use windows::core::{GUID, PWSTR};

use crate::webcam_frame::{CamError, Camera, Frame};

#[path = "webcam_win_reader.rs"]
mod reader;
#[path = "webcam_slot.rs"]
mod slot;

pub struct Capture {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Drop for Capture {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            thread.join().ok();
        }
    }
}

pub fn cameras() -> Result<Vec<Camera>, CamError> {
    std::thread::Builder::new()
        .name("webcam-list".into())
        .spawn(enumerate)
        .map_err(|e| CamError::Failed(e.to_string()))?
        .join()
        .map_err(|_| CamError::Failed("camera enumeration panicked".into()))?
}

pub fn start(id: &str) -> Result<(Capture, flume::Receiver<Frame>), CamError> {
    let (latest, rx) = slot::channel();
    let (ready_tx, ready_rx) = flume::bounded(1);
    let stop = Arc::new(AtomicBool::new(false));
    let flag = stop.clone();
    let id = id.to_owned();
    let thread = std::thread::Builder::new()
        .name("webcam".into())
        .spawn(move || reader::run(&id, &latest, &flag, &ready_tx))
        .map_err(|e| CamError::Failed(e.to_string()))?;
    let capture = Capture {
        stop,
        thread: Some(thread),
    };
    match ready_rx.recv() {
        Ok(Ok(())) => Ok((capture, rx)),
        Ok(Err(e)) => Err(e),
        Err(_) => Err(CamError::Failed("the capture thread ended".into())),
    }
}

struct Mf {
    com: bool,
}

impl Mf {
    fn start() -> Result<Self, CamError> {
        // SAFETY: COM is initialised on the current worker thread and released in Drop.
        let com = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok();
        // SAFETY: MFStartup is reference counted and balanced by MFShutdown in Drop.
        if let Err(e) = unsafe { MFStartup(MF_VERSION, MFSTARTUP_FULL) } {
            if com {
                // SAFETY: balances the successful CoInitializeEx above on the same thread.
                unsafe { CoUninitialize() };
            }
            return Err(fail(e));
        }
        Ok(Self { com })
    }
}

impl Drop for Mf {
    fn drop(&mut self) {
        // SAFETY: balances MFStartup and CoInitializeEx made on this thread in Mf::start.
        unsafe {
            MFShutdown().ok();
            if self.com {
                CoUninitialize();
            }
        }
    }
}

fn fail(e: windows::core::Error) -> CamError {
    if e.code() == E_ACCESSDENIED {
        CamError::Denied
    } else {
        CamError::Failed(e.message())
    }
}

fn attributes(size: u32) -> Result<IMFAttributes, CamError> {
    let mut attributes = None;
    // SAFETY: the out pointer refers to a live Option the call fills.
    unsafe { MFCreateAttributes(&mut attributes, size) }.map_err(fail)?;
    attributes.ok_or_else(|| CamError::Failed("MFCreateAttributes returned nothing".into()))
}

fn video_attributes(size: u32) -> Result<IMFAttributes, CamError> {
    let attributes = attributes(size)?;
    // SAFETY: both GUIDs are constants that outlive the call.
    unsafe {
        attributes.SetGUID(
            &MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE,
            &MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_GUID,
        )
    }
    .map_err(fail)?;
    Ok(attributes)
}

fn enumerate() -> Result<Vec<Camera>, CamError> {
    let _mf = Mf::start()?;
    let attributes = video_attributes(1)?;
    let mut list: *mut Option<IMFActivate> = std::ptr::null_mut();
    let mut count = 0u32;
    // SAFETY: the out pointers refer to live locals the call fills.
    unsafe { MFEnumDeviceSources(&attributes, &mut list, &mut count) }.map_err(fail)?;
    let mut cameras = Vec::new();
    if list.is_null() {
        return Ok(cameras);
    }
    // SAFETY: MFEnumDeviceSources returned count activation objects in a CoTaskMem array we own.
    let items = unsafe { std::slice::from_raw_parts_mut(list, count as usize) };
    for item in items.iter_mut() {
        let Some(activate) = item.take() else {
            continue;
        };
        let id = text(
            &activate,
            &MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_SYMBOLIC_LINK,
        );
        let name = text(&activate, &MF_DEVSOURCE_ATTRIBUTE_FRIENDLY_NAME);
        if let Some(id) = id {
            let name = name.unwrap_or_else(|| id.clone());
            cameras.push(Camera { id, name });
        }
    }
    // SAFETY: every element was taken and released above; the array itself is CoTaskMem memory.
    unsafe { CoTaskMemFree(Some(list.cast_const().cast())) };
    Ok(cameras)
}

fn text(attributes: &IMFAttributes, key: &GUID) -> Option<String> {
    let mut value = PWSTR::null();
    let mut length = 0u32;
    // SAFETY: the out pointers refer to live locals; the string is freed with CoTaskMemFree below.
    unsafe { attributes.GetAllocatedString(key, &mut value, &mut length) }.ok()?;
    // SAFETY: GetAllocatedString returned a valid null-terminated wide string.
    let text = unsafe { value.to_string() }.ok();
    // SAFETY: the string was allocated by Media Foundation with CoTaskMemAlloc.
    unsafe { CoTaskMemFree(Some(value.0.cast_const().cast())) };
    text
}
