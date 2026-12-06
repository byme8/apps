use objc2::rc::Retained;
use objc2::runtime::NSObjectProtocol;
use objc2::{AllocAnyThread, DefinedClass, define_class, msg_send};
use objc2_av_foundation::{
    AVCaptureConnection, AVCaptureOutput, AVCaptureVideoDataOutputSampleBufferDelegate,
};
use objc2_core_media::CMSampleBuffer;
use objc2_core_video::{
    CVPixelBuffer, CVPixelBufferGetBaseAddress, CVPixelBufferGetBytesPerRow,
    CVPixelBufferGetHeight, CVPixelBufferGetPixelFormatType, CVPixelBufferGetWidth,
    CVPixelBufferLockBaseAddress, CVPixelBufferLockFlags, CVPixelBufferUnlockBaseAddress,
    kCVPixelFormatType_32BGRA, kCVReturnSuccess,
};
use objc2_foundation::NSObject;

use super::slot::Latest;
use crate::webcam_frame::Frame;

define_class!(
    #[unsafe(super(NSObject))]
    #[name = "NobsStartWebcamDelegate"]
    #[ivars = Latest]
    pub struct Delegate;

    unsafe impl NSObjectProtocol for Delegate {}

    unsafe impl AVCaptureVideoDataOutputSampleBufferDelegate for Delegate {
        #[unsafe(method(captureOutput:didOutputSampleBuffer:fromConnection:))]
        fn did_output(
            &self,
            _output: &AVCaptureOutput,
            sample: &CMSampleBuffer,
            _connection: &AVCaptureConnection,
        ) {
            let latest = self.ivars();
            if !latest.wanted() {
                return;
            }
            // SAFETY: AVFoundation hands a valid sample buffer for the duration of the callback.
            let Some(buffer) = (unsafe { sample.image_buffer() }) else {
                return;
            };
            if let Some(frame) = copy(&buffer) {
                latest.push(frame);
            }
        }
    }
);

impl Delegate {
    pub fn new(latest: Latest) -> Retained<Self> {
        let this = Self::alloc().set_ivars(latest);
        // SAFETY: NSObject's init takes no arguments and returns the initialised receiver.
        unsafe { msg_send![super(this), init] }
    }
}

fn copy(buffer: &CVPixelBuffer) -> Option<Frame> {
    if CVPixelBufferGetPixelFormatType(buffer) != kCVPixelFormatType_32BGRA {
        return None;
    }
    // SAFETY: the buffer is a live CVPixelBuffer retained by the caller; it is unlocked below.
    if unsafe { CVPixelBufferLockBaseAddress(buffer, CVPixelBufferLockFlags::ReadOnly) }
        != kCVReturnSuccess
    {
        return None;
    }
    let width = CVPixelBufferGetWidth(buffer);
    let height = CVPixelBufferGetHeight(buffer);
    let stride = CVPixelBufferGetBytesPerRow(buffer);
    let base = CVPixelBufferGetBaseAddress(buffer)
        .cast::<u8>()
        .cast_const();
    let row = width * 4;
    let mut bgra = Vec::with_capacity(row * height);
    if !base.is_null() && stride >= row {
        for y in 0..height {
            // SAFETY: the base address stays locked and maps height rows of stride bytes,
            // each holding at least row bytes of pixels.
            bgra.extend_from_slice(unsafe {
                std::slice::from_raw_parts(base.add(y * stride), row)
            });
        }
    }
    // SAFETY: balances the successful read-only lock above.
    unsafe { CVPixelBufferUnlockBaseAddress(buffer, CVPixelBufferLockFlags::ReadOnly) };
    (width > 0 && bgra.len() == row * height).then_some(Frame {
        width: width as u32,
        height: height as u32,
        bgra,
    })
}
