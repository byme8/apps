use std::ffi::{CString, c_void};

use objc2::rc::autoreleasepool;
use objc2::runtime::AnyObject;
use objc2::{Encode, Encoding, RefEncode, class, msg_send};

#[repr(C)]
#[derive(Clone, Copy)]
struct CGRect {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

const PAIR: &[Encoding] = &[f64::ENCODING, f64::ENCODING];

// SAFETY: four f64 fields lay out exactly like CGRect { CGPoint { x, y }, CGSize { w, h } }.
unsafe impl Encode for CGRect {
    const ENCODING: Encoding = Encoding::Struct(
        "CGRect",
        &[
            Encoding::Struct("CGPoint", PAIR),
            Encoding::Struct("CGSize", PAIR),
        ],
    );
}

// SAFETY: a pointer to CGRect is NSRect*, encoded `^{CGRect=...}`.
unsafe impl RefEncode for CGRect {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}

#[repr(C)]
struct CGImage {
    _opaque: [u8; 0],
}

// SAFETY: CGImage is only ever handled behind a pointer, matching CGImageRef's `^{CGImage=}`.
unsafe impl RefEncode for CGImage {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Encoding::Struct("CGImage", &[]));
}

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGColorSpaceCreateDeviceRGB() -> *mut c_void;
    fn CGColorSpaceRelease(space: *mut c_void);
    fn CGBitmapContextCreate(
        data: *mut c_void,
        width: usize,
        height: usize,
        bits_per_component: usize,
        bytes_per_row: usize,
        space: *mut c_void,
        bitmap_info: u32,
    ) -> *mut c_void;
    fn CGContextDrawImage(ctx: *mut c_void, rect: CGRect, image: *mut c_void);
    fn CGContextRelease(ctx: *mut c_void);
}

const K_CG_BITMAP_BYTE_ORDER_32_LITTLE: u32 = 2 << 12;
const K_CG_IMAGE_ALPHA_PREMULTIPLIED_FIRST: u32 = 2;

pub fn load(path: &str, size: u32) -> Option<(u32, u32, Vec<u8>)> {
    if size == 0 {
        return None;
    }
    let c_path = CString::new(path).ok()?;
    autoreleasepool(|_| unsafe {
        let ns_str: *mut AnyObject =
            msg_send![class!(NSString), stringWithUTF8String: c_path.as_ptr()];
        if ns_str.is_null() {
            return None;
        }
        let ws: *mut AnyObject = msg_send![class!(NSWorkspace), sharedWorkspace];
        let icon: *mut AnyObject = msg_send![ws, iconForFile: ns_str];
        if icon.is_null() {
            return None;
        }
        let side = size as f64;
        let mut rect = CGRect {
            x: 0.0,
            y: 0.0,
            w: side,
            h: side,
        };
        let null_obj = std::ptr::null_mut::<AnyObject>();
        let cg: *mut CGImage = msg_send![
            icon,
            CGImageForProposedRect: &mut rect as *mut CGRect,
            context: null_obj,
            hints: null_obj
        ];
        if cg.is_null() {
            return None;
        }
        let mut bgra = vec![0u8; (size * size * 4) as usize];
        let space = CGColorSpaceCreateDeviceRGB();
        let flags = K_CG_BITMAP_BYTE_ORDER_32_LITTLE | K_CG_IMAGE_ALPHA_PREMULTIPLIED_FIRST;
        let ctx = CGBitmapContextCreate(
            bgra.as_mut_ptr().cast(),
            size as usize,
            size as usize,
            8,
            (size * 4) as usize,
            space,
            flags,
        );
        CGColorSpaceRelease(space);
        if ctx.is_null() {
            return None;
        }
        CGContextDrawImage(
            ctx,
            CGRect {
                x: 0.0,
                y: 0.0,
                w: side,
                h: side,
            },
            cg.cast(),
        );
        CGContextRelease(ctx);
        crate::icon_pixels::straighten(&mut bgra);
        Some((size, size, bgra))
    })
}
