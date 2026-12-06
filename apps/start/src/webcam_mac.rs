use std::cmp::Ordering;

use block2::RcBlock;
use dispatch2::{DispatchQueue, DispatchQueueAttr};
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, Bool, ProtocolObject};
use objc2_av_foundation::{
    AVAuthorizationStatus, AVCaptureDevice, AVCaptureDeviceDiscoverySession, AVCaptureDeviceInput,
    AVCaptureDevicePosition, AVCaptureDeviceTypeBuiltInWideAngleCamera,
    AVCaptureDeviceTypeExternal, AVCaptureSession, AVCaptureVideoDataOutput, AVMediaType,
    AVMediaTypeVideo,
};
use objc2_core_media::CMVideoFormatDescriptionGetDimensions;
use objc2_core_video::{kCVPixelBufferPixelFormatTypeKey, kCVPixelFormatType_32BGRA};
use objc2_foundation::{NSArray, NSDictionary, NSNumber, NSString};

use crate::webcam_frame::{CamError, Camera, Frame};

#[path = "webcam_mac_delegate.rs"]
mod delegate;
#[path = "webcam_slot.rs"]
mod slot;

const MAX_WIDTH: i32 = 1920;
const MAX_HEIGHT: i32 = 1080;
const SMOOTH_FPS: f64 = 24.0;

pub struct Capture {
    session: Retained<AVCaptureSession>,
    output: Retained<AVCaptureVideoDataOutput>,
    _delegate: Retained<delegate::Delegate>,
}

// SAFETY: AVCaptureSession and AVCaptureVideoDataOutput may be stopped and reconfigured from any
// thread; Apple recommends driving the session off the main thread.
unsafe impl Send for Capture {}

impl Drop for Capture {
    fn drop(&mut self) {
        // SAFETY: the session and output are alive; clearing the delegate requires a nil queue.
        unsafe {
            self.session.stopRunning();
            self.output.setSampleBufferDelegate_queue(None, None);
        }
    }
}

pub fn cameras() -> Result<Vec<Camera>, CamError> {
    Ok(devices()?
        .iter()
        .map(|device| {
            // SAFETY: plain property reads on a device returned by the discovery session.
            let (id, name) = unsafe { (device.uniqueID(), device.localizedName()) };
            Camera {
                id: id.to_string(),
                name: name.to_string(),
            }
        })
        .collect())
}

pub fn start(id: &str) -> Result<(Capture, flume::Receiver<Frame>), CamError> {
    authorize()?;
    let device = devices()?
        .iter()
        // SAFETY: plain property read on a device returned by the discovery session.
        .find(|device| unsafe { device.uniqueID() }.to_string() == id)
        .ok_or_else(|| CamError::Failed(format!("camera {id} not found")))?;
    // SAFETY: the device is a video capture device from the discovery session.
    let input = unsafe { AVCaptureDeviceInput::deviceInputWithDevice_error(&device) }
        .map_err(|e| CamError::Failed(e.localizedDescription().to_string()))?;
    let (latest, rx) = slot::channel();
    let delegate = delegate::Delegate::new(latest);
    let queue = DispatchQueue::new("nobs.start.webcam", DispatchQueueAttr::SERIAL);
    // SAFETY: every object is freshly created and alive; the queue is serial as the delegate API
    // requires, and the configuration block is balanced by commitConfiguration on every path.
    unsafe {
        let session = AVCaptureSession::new();
        let output = AVCaptureVideoDataOutput::new();
        output.setVideoSettings(Some(&bgra_settings()));
        output.setAlwaysDiscardsLateVideoFrames(true);
        output.setSampleBufferDelegate_queue(
            Some(ProtocolObject::from_ref(&*delegate)),
            Some(&queue),
        );
        session.beginConfiguration();
        if !session.canAddInput(&input) || !session.canAddOutput(&output) {
            session.commitConfiguration();
            output.setSampleBufferDelegate_queue(None, None);
            return Err(CamError::Failed(
                "the camera cannot be added to a capture session".into(),
            ));
        }
        session.addInput(&input);
        session.addOutput(&output);
        pick_format(&device);
        session.commitConfiguration();
        session.startRunning();
        Ok((
            Capture {
                session,
                output,
                _delegate: delegate,
            },
            rx,
        ))
    }
}

fn video() -> Result<&'static AVMediaType, CamError> {
    // SAFETY: AVMediaTypeVideo is an immutable constant exported by AVFoundation.
    unsafe { AVMediaTypeVideo }.ok_or_else(|| CamError::Failed("AVMediaTypeVideo missing".into()))
}

fn devices() -> Result<Retained<NSArray<AVCaptureDevice>>, CamError> {
    let media = video()?;
    // SAFETY: the device-type constants are immutable NSStrings exported by AVFoundation
    // (External needs macOS 14).
    let kinds = unsafe {
        [
            AVCaptureDeviceTypeBuiltInWideAngleCamera,
            AVCaptureDeviceTypeExternal,
        ]
    };
    let types = NSArray::from_slice(&kinds);
    // SAFETY: the arguments are valid device types, a media type and a position.
    Ok(unsafe {
        AVCaptureDeviceDiscoverySession::discoverySessionWithDeviceTypes_mediaType_position(
            &types,
            Some(media),
            AVCaptureDevicePosition::Unspecified,
        )
        .devices()
    })
}

fn authorize() -> Result<(), CamError> {
    let media = video()?;
    // SAFETY: a class method taking a valid media type.
    match unsafe { AVCaptureDevice::authorizationStatusForMediaType(media) } {
        AVAuthorizationStatus::Authorized => Ok(()),
        AVAuthorizationStatus::NotDetermined => request(media),
        _ => Err(CamError::Denied),
    }
}

fn request(media: &AVMediaType) -> Result<(), CamError> {
    let (tx, rx) = flume::bounded(1);
    let handler: RcBlock<dyn Fn(Bool)> = RcBlock::new(move |granted: Bool| {
        tx.try_send(granted.as_bool()).ok();
    });
    // SAFETY: the handler is a heap block AVFoundation copies and calls once on its own queue.
    unsafe { AVCaptureDevice::requestAccessForMediaType_completionHandler(media, &handler) };
    match rx.recv() {
        Ok(true) => Ok(()),
        _ => Err(CamError::Denied),
    }
}

fn bgra_settings() -> Retained<NSDictionary<NSString, AnyObject>> {
    // SAFETY: the key is an immutable CFString constant, toll-free bridged to NSString.
    let key: &NSString =
        unsafe { &*std::ptr::from_ref(kCVPixelBufferPixelFormatTypeKey).cast::<NSString>() };
    let value = NSNumber::new_u32(kCVPixelFormatType_32BGRA);
    let object: &AnyObject = &value;
    NSDictionary::from_slices(&[key], &[object])
}

fn pick_format(device: &AVCaptureDevice) {
    // SAFETY: read-only queries of the device's formats and their descriptions.
    let best = unsafe { device.formats() }
        .iter()
        .filter_map(|format| {
            // SAFETY: video formats carry a video format description and frame-rate ranges.
            let (size, fps) = unsafe {
                let size = CMVideoFormatDescriptionGetDimensions(&format.formatDescription());
                let fps = format
                    .videoSupportedFrameRateRanges()
                    .iter()
                    .map(|range| range.maxFrameRate())
                    .fold(0.0, f64::max);
                (size, fps)
            };
            let fits = size.width <= MAX_WIDTH && size.height <= MAX_HEIGHT;
            let key = (
                fps >= SMOOTH_FPS,
                i64::from(size.width) * i64::from(size.height),
                fps,
            );
            fits.then_some((key, format))
        })
        .max_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(Ordering::Equal));
    if let Some((_, format)) = best {
        // SAFETY: the format belongs to this device, and setActiveFormat runs under its lock.
        unsafe {
            if device.lockForConfiguration().is_ok() {
                device.setActiveFormat(&format);
                device.unlockForConfiguration();
            }
        }
    }
}
