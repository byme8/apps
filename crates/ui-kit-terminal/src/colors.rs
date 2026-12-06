use alacritty_terminal::term::cell::Flags;
use alacritty_terminal::term::color::Colors;
use alacritty_terminal::vte::ansi::{Color, NamedColor, Rgb};
use gpui::Rgba;
use ui_kit_gpui::theme::{lerp, palette, syntax_colors, tint};

const DIM_ALPHA: f32 = 0.66;
const BRIGHT_MIX: f32 = 0.25;
const NAMED_FOREGROUND: usize = NamedColor::Foreground as usize;
const NAMED_BACKGROUND: usize = NamedColor::Background as usize;

fn ansi(index: usize) -> Rgba {
    let (p, s) = (palette(), syntax_colors());
    let base = [
        p.line_strong,
        p.danger_text,
        s.string,
        s.attribute,
        s.function,
        s.keyword,
        s.ty,
        p.text,
    ];
    match index {
        0..8 => base[index],
        8 => p.text_dim,
        15 => p.text_strong,
        _ => lerp(base[index - 8], p.text_strong, BRIGHT_MIX),
    }
}

fn level(step: usize) -> u8 {
    if step == 0 { 0 } else { (55 + 40 * step) as u8 }
}

fn rgba(c: Rgb) -> Rgba {
    Rgba {
        r: f32::from(c.r) / 255.0,
        g: f32::from(c.g) / 255.0,
        b: f32::from(c.b) / 255.0,
        a: 1.0,
    }
}

fn indexed(index: usize, colors: &Colors) -> Rgba {
    if let Some(Some(c)) = (index < 256).then(|| colors[index]) {
        return rgba(c);
    }
    match index {
        0..16 => ansi(index),
        16..232 => {
            let i = index - 16;
            rgba(Rgb {
                r: level(i / 36),
                g: level((i / 6) % 6),
                b: level(i % 6),
            })
        }
        _ => {
            let v = (8 + 10 * (index.min(255) - 232)) as u8;
            rgba(Rgb { r: v, g: v, b: v })
        }
    }
}

fn named(name: NamedColor, colors: &Colors) -> Rgba {
    if let Some(c) = colors[name] {
        return rgba(c);
    }
    let p = palette();
    match name {
        NamedColor::Foreground => p.text,
        NamedColor::Background => p.canvas,
        NamedColor::Cursor => p.text_strong,
        NamedColor::BrightForeground => p.text_strong,
        NamedColor::DimForeground => p.text_dim,
        n if (n as usize) < 16 => ansi(n as usize),
        n => tint(
            ansi((n as usize).saturating_sub(NamedColor::DimBlack as usize) % 8),
            DIM_ALPHA,
        ),
    }
}

pub(crate) fn foreground(color: Color, flags: Flags, colors: &Colors) -> Rgba {
    let c = match color {
        Color::Spec(c) => rgba(c),
        Color::Indexed(i) => indexed(usize::from(i), colors),
        Color::Named(n) => named(n, colors),
    };
    if flags.contains(Flags::DIM) {
        tint(c, DIM_ALPHA)
    } else {
        c
    }
}

pub(crate) fn background(color: Color, colors: &Colors) -> Option<Rgba> {
    match color {
        Color::Named(NamedColor::Background) => colors[NamedColor::Background].map(rgba),
        Color::Spec(c) => Some(rgba(c)),
        Color::Indexed(i) => Some(indexed(usize::from(i), colors)),
        Color::Named(n) => Some(named(n, colors)),
    }
}

pub(crate) fn report(index: usize, colors: &Colors) -> Rgb {
    let c = match index {
        NAMED_FOREGROUND => named(NamedColor::Foreground, colors),
        NAMED_BACKGROUND => named(NamedColor::Background, colors),
        i if i < 256 => indexed(i, colors),
        _ => named(NamedColor::Cursor, colors),
    };
    let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    Rgb {
        r: byte(c.r),
        g: byte(c.g),
        b: byte(c.b),
    }
}
