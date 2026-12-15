use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{Bounds, Corners, Pixels, RenderImage, Rgba, Window, point, px, size};
use image::{Frame, RgbaImage};

const BAYER: [[u8; 8]; 8] = [
    [0, 32, 8, 40, 2, 34, 10, 42],
    [48, 16, 56, 24, 50, 18, 58, 26],
    [12, 44, 4, 36, 14, 46, 6, 38],
    [60, 28, 52, 20, 62, 30, 54, 22],
    [3, 35, 11, 43, 1, 33, 9, 41],
    [51, 19, 59, 27, 49, 17, 57, 25],
    [15, 47, 7, 39, 13, 45, 5, 37],
    [63, 31, 55, 23, 61, 29, 53, 21],
];

pub fn threshold(x: i32, y: i32) -> f32 {
    (f32::from(BAYER[y.rem_euclid(8) as usize][x.rem_euclid(8) as usize]) + 0.5) / 64.0
}

pub fn on(level: f32, x: i32, y: i32) -> bool {
    level > threshold(x, y)
}

pub fn ramp(stops: &[Rgba], depth: f32, x: i32, y: i32) -> Rgba {
    let last = stops.len() - 1;
    let at = depth.clamp(0.0, 1.0) * last as f32;
    let lower = (at.floor() as usize).min(last);
    let upper = (lower + 1).min(last);
    if on(at - lower as f32, x, y) {
        stops[upper]
    } else {
        stops[lower]
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Cell {
    pub x: i32,
    pub y: i32,
    pub columns: i32,
    pub rows: i32,
}

impl Cell {
    pub fn u(&self) -> f32 {
        (self.x as f32 + 0.5) / self.columns as f32
    }

    pub fn v(&self) -> f32 {
        (self.y as f32 + 0.5) / self.rows as f32
    }

    pub fn coarse(&self, factor: i32) -> Cell {
        let factor = factor.max(1);
        Cell {
            x: self.x.div_euclid(factor),
            y: self.y.div_euclid(factor),
            columns: (self.columns + factor - 1) / factor,
            rows: (self.rows + factor - 1) / factor,
        }
    }
}

#[derive(Clone, Default)]
pub struct Surface(Rc<RefCell<Option<Arc<RenderImage>>>>);

fn bgra(color: Rgba) -> [u8; 4] {
    let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    [byte(color.b), byte(color.g), byte(color.r), byte(color.a)]
}

pub fn paint(
    surface: &Surface,
    bounds: Bounds<Pixels>,
    cell: f32,
    window: &mut Window,
    mut shade: impl FnMut(Cell) -> Option<Rgba>,
) {
    let Some(Grid {
        scale,
        step,
        width,
        height,
        columns,
        rows,
    }) = Grid::new(bounds, cell, window)
    else {
        return;
    };
    let stride = width * 4;
    let mut pixels = vec![0u8; stride * height];
    for y in 0..rows {
        let top = y * step * stride;
        for x in 0..columns {
            let cell = Cell {
                x: x as i32,
                y: y as i32,
                columns: columns as i32,
                rows: rows as i32,
            };
            let Some(color) = shade(cell) else {
                continue;
            };
            let value = bgra(color);
            let left = top + x * step * 4;
            let right = top + ((x + 1) * step).min(width) * 4;
            for texel in pixels[left..right].as_chunks_mut::<4>().0 {
                *texel = value;
            }
        }
        for copy in 1..step.min(height - y * step) {
            pixels.copy_within(top..top + stride, top + copy * stride);
        }
    }
    present(surface, pixels, (width, height), bounds, scale, window);
}

struct Grid {
    scale: f32,
    step: usize,
    width: usize,
    height: usize,
    columns: usize,
    rows: usize,
}

impl Grid {
    fn new(bounds: Bounds<Pixels>, cell: f32, window: &Window) -> Option<Grid> {
        let scale = window.scale_factor();
        let step = (cell * scale).round().max(1.0) as usize;
        let width = (f32::from(bounds.size.width) * scale).round() as usize;
        let height = (f32::from(bounds.size.height) * scale).round() as usize;
        (width > 0 && height > 0).then(|| Grid {
            scale,
            step,
            width,
            height,
            columns: width.div_ceil(step),
            rows: height.div_ceil(step),
        })
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Dot {
    pub size: f32,
    pub color: Rgba,
    pub split: f32,
    pub round: bool,
}

type Light = [f32; 4];

fn blur(light: &mut [Light], columns: usize, rows: usize, radius: usize) {
    let mut pass = |stride: usize, lines: usize, length: usize, across: usize| {
        let source = light.to_vec();
        for line in 0..lines {
            for at in 0..length {
                let (from, to) = (at.saturating_sub(radius), (at + radius).min(length - 1));
                let mut sum = [0.0; 4];
                for near in from..=to {
                    let cell = source[line * across + near * stride];
                    sum = [
                        sum[0] + cell[0],
                        sum[1] + cell[1],
                        sum[2] + cell[2],
                        sum[3] + cell[3],
                    ];
                }
                light[line * across + at * stride] = sum.map(|v| v / (2 * radius + 1) as f32);
            }
        }
    };
    for _ in 0..2 {
        pass(1, rows, columns, columns);
        pass(columns, columns, rows, 1);
    }
}

fn sample(light: &[Light], columns: usize, rows: usize, x: f32, y: f32) -> Light {
    let (x, y) = (
        x.clamp(0.0, columns as f32 - 1.0),
        y.clamp(0.0, rows as f32 - 1.0),
    );
    let (left, top) = (x as usize, y as usize);
    let (right, bottom) = ((left + 1).min(columns - 1), (top + 1).min(rows - 1));
    let (fx, fy) = (x - left as f32, y - top as f32);
    let at = |cx: usize, cy: usize| light[cy * columns + cx];
    let (a, b, c, d) = (
        at(left, top),
        at(right, top),
        at(left, bottom),
        at(right, bottom),
    );
    std::array::from_fn(|i| {
        (a[i] * (1.0 - fx) + b[i] * fx) * (1.0 - fy) + (c[i] * (1.0 - fx) + d[i] * fx) * fy
    })
}

pub fn halftone(
    surface: &Surface,
    bounds: Bounds<Pixels>,
    pitch: f32,
    bloom: (usize, f32),
    window: &mut Window,
    mut shade: impl FnMut(Cell) -> Option<Dot>,
) {
    let Some(Grid {
        scale,
        step,
        width,
        height,
        columns,
        rows,
    }) = Grid::new(bounds, pitch, window)
    else {
        return;
    };
    let dots: Vec<Option<Dot>> = (0..columns * rows)
        .map(|i| {
            let cell = Cell {
                x: (i % columns) as i32,
                y: (i / columns) as i32,
                columns: columns as i32,
                rows: rows as i32,
            };
            shade(cell).filter(|dot| dot.size > 0.02)
        })
        .collect();
    let mut light: Vec<Light> = dots
        .iter()
        .map(|dot| {
            dot.map_or([0.0; 4], |d| {
                [
                    d.color.b * d.color.a,
                    d.color.g * d.color.a,
                    d.color.r * d.color.a,
                    d.color.a,
                ]
            })
        })
        .collect();
    blur(&mut light, columns, rows, bloom.0);
    let mut pixels = vec![0u8; width * height * 4];
    let pitch = step as f32;
    for py in 0..height {
        let y = py / step;
        let dy = py as f32 + 0.5 - (y as f32 + 0.5) * pitch;
        for px in 0..width {
            let x = px / step;
            let glow = sample(
                &light,
                columns,
                rows,
                (px as f32 + 0.5) / pitch - 0.5,
                (py as f32 + 0.5) / pitch - 0.5,
            );
            let mut out = glow.map(|v| (v * bloom.1).min(1.0));
            if let Some(dot) = dots[y * columns + x] {
                let dx = px as f32 + 0.5 - (x as f32 + 0.5) * pitch;
                let radius = dot.size.min(1.0) * 0.5 * pitch;
                let shift = dot.split * pitch;
                let cover = [
                    (dot.color.b, shift),
                    (dot.color.g, 0.0),
                    (dot.color.r, -shift),
                ]
                .map(|(value, offset)| {
                    let reach = if dot.round {
                        (dx - offset).hypot(dy)
                    } else {
                        (dx - offset).abs().max(dy.abs())
                    };
                    ((radius - reach + 0.5).clamp(0.0, 1.0) * dot.color.a, value)
                });
                let alpha = cover[0].0.max(cover[1].0).max(cover[2].0);
                out = std::array::from_fn(|i| {
                    let own = if i < 3 {
                        cover[i].0 * cover[i].1
                    } else {
                        alpha
                    };
                    own + out[i] * (1.0 - alpha)
                });
            }
            if out[3] > 0.0 {
                let texel = &mut pixels[(py * width + px) * 4..][..4];
                for i in 0..3 {
                    texel[i] = ((out[i] / out[3]).min(1.0) * 255.0) as u8;
                }
                texel[3] = (out[3] * 255.0) as u8;
            }
        }
    }
    present(surface, pixels, (width, height), bounds, scale, window);
}

fn present(
    surface: &Surface,
    pixels: Vec<u8>,
    (width, height): (usize, usize),
    bounds: Bounds<Pixels>,
    scale: f32,
    window: &mut Window,
) {
    let Some(buffer) = RgbaImage::from_raw(width as u32, height as u32, pixels) else {
        return;
    };
    let image = Arc::new(RenderImage::new(vec![Frame::new(buffer)]));
    let origin = point(
        px((f32::from(bounds.origin.x) * scale).round() / scale),
        px((f32::from(bounds.origin.y) * scale).round() / scale),
    );
    let target = Bounds::new(
        origin,
        size(px(width as f32 / scale), px(height as f32 / scale)),
    );
    let _ = window.paint_image(target, target, Corners::default(), image.clone(), 0, false);
    if let Some(previous) = surface.0.replace(Some(image)) {
        let _ = window.drop_image(previous);
    }
}
