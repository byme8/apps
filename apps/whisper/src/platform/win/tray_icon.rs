use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CreateBitmap, CreateDIBSection, DIB_RGB_COLORS,
    DeleteObject, HGDIOBJ,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateIconIndirect, GetSystemMetrics, HICON, ICONINFO, SM_CXSMICON,
};

use crate::platform::TrayIcon;

type Rgb = [u8; 3];

const VIEW: f32 = 256.0;
const SAMPLES: u32 = 4;
const TILE: Rgb = [0x2E, 0x27, 0x40];
const PILL: Rgb = [0xF2, 0xEE, 0xFA];
const PILL_PAUSED: Rgb = [0x8A, 0x84, 0x9A];
const ORCHID: Rgb = [0xD5, 0x6C, 0xF2];
const RECORDING: Rgb = [0xFF, 0x4D, 0x5E];
const BUSY: Rgb = [0x4D, 0xA3, 0xFF];
const PROBLEM: Rgb = [0xF5, 0xA5, 0x24];

struct Shape {
    rect: [f32; 4],
    radius: f32,
    color: Rgb,
}

fn shapes(icon: TrayIcon) -> Vec<Shape> {
    let (pill, dot) = match icon {
        TrayIcon::Idle => (PILL, ORCHID),
        TrayIcon::Paused => (PILL_PAUSED, PILL_PAUSED),
        TrayIcon::Recording => (PILL, RECORDING),
        TrayIcon::Busy => (PILL, BUSY),
        TrayIcon::Problem => (PILL, PROBLEM),
    };
    let shape = |rect, radius, color| Shape {
        rect,
        radius,
        color,
    };
    vec![
        shape([8.0, 8.0, 240.0, 240.0], 64.0, TILE),
        shape([34.0, 104.0, 24.0, 48.0], 12.0, pill),
        shape([68.0, 72.0, 24.0, 112.0], 12.0, pill),
        shape([164.0, 72.0, 24.0, 112.0], 12.0, pill),
        shape([198.0, 104.0, 24.0, 48.0], 12.0, pill),
        shape([104.0, 104.0, 48.0, 48.0], 14.0, dot),
    ]
}

fn inside(shape: &Shape, x: f32, y: f32) -> bool {
    let [left, top, width, height] = shape.rect;
    let r = shape.radius;
    let cx = x.clamp(left + r, left + width - r);
    let cy = y.clamp(top + r, top + height - r);
    let (dx, dy) = (x - cx, y - cy);
    x >= left && x <= left + width && y >= top && y <= top + height && dx * dx + dy * dy <= r * r
}

fn render(icon: TrayIcon, size: u32) -> Vec<u8> {
    let shapes = shapes(icon);
    let step = VIEW / (size * SAMPLES) as f32;
    let mut pixels = Vec::with_capacity((size * size * 4) as usize);
    for py in 0..size {
        for px in 0..size {
            let mut sum = [0f32; 4];
            for sy in 0..SAMPLES {
                for sx in 0..SAMPLES {
                    let x = ((px * SAMPLES + sx) as f32 + 0.5) * step;
                    let y = ((py * SAMPLES + sy) as f32 + 0.5) * step;
                    if let Some(shape) = shapes.iter().rev().find(|s| inside(s, x, y)) {
                        for (channel, value) in shape.color.iter().enumerate() {
                            sum[channel] += f32::from(*value);
                        }
                        sum[3] += 1.0;
                    }
                }
            }
            let count = sum[3].max(1.0);
            let alpha = sum[3] / (SAMPLES * SAMPLES) as f32;
            let channel = |i: usize| (sum[i] / count) as u8;
            pixels.extend([channel(2), channel(1), channel(0), (alpha * 255.0) as u8]);
        }
    }
    pixels
}

pub(super) fn create(icon: TrayIcon) -> Option<HICON> {
    // SAFETY: GetSystemMetrics has no preconditions.
    let size = unsafe { GetSystemMetrics(SM_CXSMICON) }.clamp(16, 64) as u32;
    let pixels = render(icon, size);
    let info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: size as i32,
            biHeight: -(size as i32),
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    // SAFETY: the DIB section is sized for `pixels`, which is copied in before the icon is made;
    // both bitmaps are deleted after CreateIconIndirect copies them.
    unsafe {
        let mut bits = std::ptr::null_mut();
        let color = CreateDIBSection(None, &info, DIB_RGB_COLORS, &mut bits, None, 0).ok()?;
        std::ptr::copy_nonoverlapping(pixels.as_ptr(), bits.cast::<u8>(), pixels.len());
        let mask = CreateBitmap(size as i32, size as i32, 1, 1, None);
        let icon = CreateIconIndirect(&ICONINFO {
            fIcon: true.into(),
            hbmMask: mask,
            hbmColor: color,
            ..Default::default()
        });
        let _ = DeleteObject(HGDIOBJ(color.0));
        let _ = DeleteObject(HGDIOBJ(mask.0));
        icon.ok()
    }
}
