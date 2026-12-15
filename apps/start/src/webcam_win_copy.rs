use windows::Win32::Media::MediaFoundation::{IMF2DBuffer, IMFSample};
use windows::core::Interface;

use crate::webcam_frame::Frame;

pub fn frame(sample: &IMFSample, width: u32, height: u32, stride: i32) -> Option<Frame> {
    let row = width as usize * 4;
    let rows = height as usize;
    if row == 0 || rows == 0 {
        return None;
    }
    // SAFETY: the sample is alive for the call; the returned buffer is a new reference.
    let buffer = unsafe { sample.ConvertToContiguousBuffer() }.ok()?;
    if let Ok(planes) = buffer.cast::<IMF2DBuffer>() {
        let mut scan0 = std::ptr::null_mut();
        let mut pitch = 0i32;
        // SAFETY: the out pointers are live locals; the lock is released below.
        unsafe { planes.Lock2D(&mut scan0, &mut pitch) }.ok()?;
        // SAFETY: Lock2D maps rows scanlines starting at scan0, pitch bytes apart (negative when
        // the image is bottom-up), until Unlock2D.
        let bgra = unsafe { gather(scan0, pitch as isize, row, rows) };
        // SAFETY: balances the successful Lock2D above.
        unsafe { planes.Unlock2D() }.ok();
        return bgra.map(|bgra| Frame {
            width,
            height,
            bgra,
        });
    }
    let mut base = std::ptr::null_mut();
    let mut length = 0u32;
    // SAFETY: the out pointers are live locals; the lock is released below.
    unsafe { buffer.Lock(&mut base, None, Some(&raw mut length)) }.ok()?;
    let pitch = stride.unsigned_abs() as usize;
    let fits = pitch >= row && (rows - 1) * pitch + row <= length as usize;
    let scan0 = if stride < 0 {
        base.wrapping_add((rows - 1) * pitch)
    } else {
        base
    };
    let bgra = if fits {
        // SAFETY: the locked buffer holds length bytes and fits checked that every row of the
        // image lies inside it, counting from scan0 in steps of stride.
        unsafe { gather(scan0, stride as isize, row, rows) }
    } else {
        None
    };
    // SAFETY: balances the successful Lock above.
    unsafe { buffer.Unlock() }.ok();
    bgra.map(|bgra| Frame {
        width,
        height,
        bgra,
    })
}

unsafe fn gather(scan0: *const u8, pitch: isize, row: usize, rows: usize) -> Option<Vec<u8>> {
    if scan0.is_null() || pitch.unsigned_abs() < row {
        return None;
    }
    let mut bgra = Vec::with_capacity(row * rows);
    for y in 0..rows {
        // SAFETY: the caller guarantees rows readable scanlines of row bytes, pitch bytes apart.
        let line = unsafe { std::slice::from_raw_parts(scan0.offset(y as isize * pitch), row) };
        bgra.extend_from_slice(line);
    }
    for pixel in bgra.chunks_exact_mut(4) {
        pixel[3] = u8::MAX;
    }
    Some(bgra)
}
