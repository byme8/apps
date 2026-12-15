use std::cmp::Ordering;
use std::sync::atomic::{AtomicBool, Ordering as AtomicOrdering};

use windows::Win32::Media::MediaFoundation::{
    IMFMediaSource, IMFMediaType, IMFSample, IMFSourceReader,
    MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_SYMBOLIC_LINK, MF_MT_DEFAULT_STRIDE,
    MF_MT_FRAME_RATE, MF_MT_FRAME_SIZE, MF_MT_MAJOR_TYPE, MF_MT_SUBTYPE,
    MF_SOURCE_READER_ALL_STREAMS, MF_SOURCE_READER_ENABLE_ADVANCED_VIDEO_PROCESSING,
    MF_SOURCE_READER_FIRST_VIDEO_STREAM, MF_SOURCE_READERF_CURRENTMEDIATYPECHANGED,
    MF_SOURCE_READERF_ENDOFSTREAM, MF_SOURCE_READERF_ERROR, MFCreateDeviceSource,
    MFCreateMediaType, MFCreateSourceReaderFromMediaSource, MFMediaType_Video, MFVideoFormat_RGB32,
};
use windows::core::PCWSTR;

use super::slot::Latest;
use super::{Mf, attributes, fail, video_attributes};
use crate::webcam_frame::CamError;

#[path = "webcam_win_copy.rs"]
mod copy;

const STREAM: u32 = MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32;
const MAX_WIDTH: u32 = 1920;
const MAX_HEIGHT: u32 = 1080;
const SMOOTH_FPS: f64 = 24.0;

struct Session {
    reader: IMFSourceReader,
    source: IMFMediaSource,
    _mf: Mf,
}

impl Drop for Session {
    fn drop(&mut self) {
        // SAFETY: the source is alive; Shutdown releases the camera device.
        unsafe { self.source.Shutdown() }.ok();
    }
}

#[derive(Clone, Copy)]
struct Layout {
    width: u32,
    height: u32,
    stride: i32,
}

pub fn run(
    id: &str,
    latest: &Latest,
    stop: &AtomicBool,
    ready: &flume::Sender<Result<(), CamError>>,
) {
    match open(id) {
        Err(e) => {
            ready.send(Err(e)).ok();
        }
        Ok(session) => {
            ready.send(Ok(())).ok();
            session.pump(latest, stop);
        }
    }
}

fn open(id: &str) -> Result<Session, CamError> {
    let mf = Mf::start()?;
    let device = video_attributes(2)?;
    let link: Vec<u16> = id.encode_utf16().chain(std::iter::once(0)).collect();
    // SAFETY: link is a null-terminated wide string that outlives the call.
    unsafe {
        device.SetString(
            &MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_SYMBOLIC_LINK,
            PCWSTR(link.as_ptr()),
        )
    }
    .map_err(fail)?;
    // SAFETY: the attributes name a video capture device by symbolic link.
    let source = unsafe { MFCreateDeviceSource(&device) }.map_err(fail)?;
    match reader_for(&source) {
        Ok(reader) => Ok(Session {
            reader,
            source,
            _mf: mf,
        }),
        Err(e) => {
            // SAFETY: the source is alive and no reader holds it.
            unsafe { source.Shutdown() }.ok();
            Err(e)
        }
    }
}

fn reader_for(source: &IMFMediaSource) -> Result<IMFSourceReader, CamError> {
    let settings = attributes(1)?;
    // SAFETY: every COM object is alive and every GUID is a constant that outlives its call.
    unsafe {
        settings
            .SetUINT32(&MF_SOURCE_READER_ENABLE_ADVANCED_VIDEO_PROCESSING, 1)
            .map_err(fail)?;
        let reader = MFCreateSourceReaderFromMediaSource(source, &settings).map_err(fail)?;
        let native = best_native(&reader);
        if let Some(native) = &native {
            reader
                .SetCurrentMediaType(STREAM, None, native)
                .map_err(fail)?;
        }
        let output = MFCreateMediaType().map_err(fail)?;
        output
            .SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)
            .map_err(fail)?;
        output
            .SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_RGB32)
            .map_err(fail)?;
        if let Some(native) = &native {
            for key in [MF_MT_FRAME_SIZE, MF_MT_FRAME_RATE] {
                if let Ok(value) = native.GetUINT64(&key) {
                    output.SetUINT64(&key, value).map_err(fail)?;
                }
            }
        }
        reader
            .SetCurrentMediaType(STREAM, None, &output)
            .map_err(fail)?;
        reader
            .SetStreamSelection(MF_SOURCE_READER_ALL_STREAMS.0 as u32, false)
            .map_err(fail)?;
        reader.SetStreamSelection(STREAM, true).map_err(fail)?;
        Ok(reader)
    }
}

fn best_native(reader: &IMFSourceReader) -> Option<IMFMediaType> {
    let mut best: Option<((bool, u64, f64), IMFMediaType)> = None;
    let mut index = 0;
    // SAFETY: reads native media types of a live reader until it reports no more.
    while let Ok(kind) = unsafe { reader.GetNativeMediaType(STREAM, index) } {
        index += 1;
        // SAFETY: attribute reads on a live media type with constant GUID keys.
        let (size, rate) = unsafe {
            (
                kind.GetUINT64(&MF_MT_FRAME_SIZE),
                kind.GetUINT64(&MF_MT_FRAME_RATE),
            )
        };
        let Ok(size) = size else { continue };
        let (width, height) = ((size >> 32) as u32, size as u32);
        if width > MAX_WIDTH || height > MAX_HEIGHT {
            continue;
        }
        let fps = rate.map_or(0.0, frame_rate);
        let key = (fps >= SMOOTH_FPS, u64::from(width) * u64::from(height), fps);
        if best
            .as_ref()
            .is_none_or(|(old, _)| key.partial_cmp(old) == Some(Ordering::Greater))
        {
            best = Some((key, kind));
        }
    }
    best.map(|(_, kind)| kind)
}

fn frame_rate(packed: u64) -> f64 {
    let (numerator, denominator) = ((packed >> 32) as u32, packed as u32);
    if denominator == 0 {
        0.0
    } else {
        f64::from(numerator) / f64::from(denominator)
    }
}

impl Session {
    fn layout(&self) -> Option<Layout> {
        // SAFETY: attribute reads on the reader's current output type with constant GUID keys.
        unsafe {
            let kind = self.reader.GetCurrentMediaType(STREAM).ok()?;
            let size = kind.GetUINT64(&MF_MT_FRAME_SIZE).ok()?;
            let (width, height) = ((size >> 32) as u32, size as u32);
            let stride = kind
                .GetUINT32(&MF_MT_DEFAULT_STRIDE)
                .map_or(width as i32 * 4, |stride| stride as i32);
            Some(Layout {
                width,
                height,
                stride,
            })
        }
    }

    fn pump(&self, latest: &Latest, stop: &AtomicBool) {
        let Some(mut layout) = self.layout() else {
            return;
        };
        let end = (MF_SOURCE_READERF_ERROR.0 | MF_SOURCE_READERF_ENDOFSTREAM.0) as u32;
        let changed = MF_SOURCE_READERF_CURRENTMEDIATYPECHANGED.0 as u32;
        while !stop.load(AtomicOrdering::Relaxed) {
            let mut flags = 0u32;
            let mut sample: Option<IMFSample> = None;
            // SAFETY: a synchronous read on the reader's own thread; the out pointers are live locals.
            let read = unsafe {
                self.reader.ReadSample(
                    STREAM,
                    0,
                    None,
                    Some(&raw mut flags),
                    None,
                    Some(&raw mut sample),
                )
            };
            if read.is_err() || flags & end != 0 {
                return;
            }
            if flags & changed != 0 {
                match self.layout() {
                    Some(next) => layout = next,
                    None => return,
                }
            }
            if let Some(sample) = sample
                && latest.wanted()
                && let Some(frame) =
                    copy::frame(&sample, layout.width, layout.height, layout.stride)
            {
                latest.push(frame);
            }
        }
    }
}
