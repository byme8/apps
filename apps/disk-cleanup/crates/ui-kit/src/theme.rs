use std::path::{Path, PathBuf};
use std::sync::Arc;

use egui::{
    Color32, Context, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, FontTweak, Id,
    Margin, Stroke, TextStyle, epaint::text::VariationCoords, vec2,
};

const STRONG_FAMILY: &str = "strong";

#[derive(Clone, Debug)]
pub struct Palette {
    pub canvas: Color32,
    pub panel: Color32,
    pub raised: Color32,
    pub raised_hover: Color32,
    pub line: Color32,
    pub line_strong: Color32,
    pub select: Color32,
    pub text: Color32,
    pub text_dim: Color32,
    pub text_strong: Color32,
    pub accent: Color32,
    pub danger: Color32,
    pub danger_text: Color32,
    pub success: Color32,
    pub icon: Color32,
    pub icon_dim: Color32,
}

#[derive(Clone, Debug)]
pub struct FontSource {
    pub file: PathBuf,
    pub weight: Option<f32>,
    pub lowered: f32,
}

impl FontSource {
    pub fn system(file: impl Into<PathBuf>) -> Self {
        Self {
            file: file.into(),
            weight: None,
            lowered: 0.0,
        }
    }

    pub fn weight(mut self, weight: f32) -> Self {
        self.weight = Some(weight);
        self
    }

    pub fn lowered(mut self, share_of_size: f32) -> Self {
        self.lowered = share_of_size;
        self
    }
}

#[derive(Clone, Debug, Default)]
pub struct Typeface {
    pub regular: Vec<FontSource>,
    pub strong: Vec<FontSource>,
}

#[derive(Clone, Debug)]
pub struct TextSizes {
    pub small: f32,
    pub body: f32,
    pub monospace: f32,
    pub heading: f32,
}

impl Default for TextSizes {
    fn default() -> Self {
        Self {
            small: 11.5,
            body: 13.5,
            monospace: 12.5,
            heading: 20.0,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Theme {
    pub dark: bool,
    pub palette: Palette,
    pub typeface: Typeface,
    pub text: TextSizes,
}

impl Theme {
    pub fn install(self, ctx: &Context) {
        ctx.set_theme(if self.dark {
            egui::Theme::Dark
        } else {
            egui::Theme::Light
        });
        ctx.set_fonts(fonts(&self.typeface));
        ctx.all_styles_mut(|style| self.style(style));
        ctx.data_mut(|data| data.insert_temp(Id::NULL, Arc::new(self)));
    }

    pub fn of(ctx: &Context) -> Arc<Theme> {
        ctx.data(|data| data.get_temp(Id::NULL))
            .expect("ui_kit::Theme::install was not called for this egui context")
    }

    fn style(&self, style: &mut egui::Style) {
        let p = &self.palette;
        style.text_styles = [
            (TextStyle::Small, body(self.text.small)),
            (TextStyle::Body, body(self.text.body)),
            (TextStyle::Button, body(self.text.body)),
            (TextStyle::Monospace, FontId::monospace(self.text.monospace)),
            (TextStyle::Heading, strong(self.text.heading)),
        ]
        .into();

        let s = &mut style.spacing;
        s.item_spacing = vec2(8.0, 6.0);
        s.button_padding = vec2(10.0, 5.0);
        s.interact_size.y = 28.0;
        s.window_margin = Margin::same(20);
        s.menu_margin = Margin::same(6);

        let v = &mut style.visuals;
        v.panel_fill = p.panel;
        v.window_fill = p.panel;
        v.window_stroke = Stroke::new(1.0, p.line);
        v.window_corner_radius = CornerRadius::same(10);
        v.menu_corner_radius = CornerRadius::same(8);
        v.extreme_bg_color = p.canvas;
        v.faint_bg_color = p.panel;
        v.weak_text_color = Some(p.text_dim);
        v.warn_fg_color = p.danger;
        v.error_fg_color = p.danger;
        v.selection.bg_fill = p.select;
        v.selection.stroke = Stroke::new(1.0, p.text_strong);

        let w = &mut v.widgets;
        w.noninteractive.bg_fill = p.panel;
        w.noninteractive.weak_bg_fill = p.panel;
        w.noninteractive.bg_stroke = Stroke::new(1.0, p.line);
        w.noninteractive.fg_stroke = Stroke::new(1.0, p.text);
        for (state, fill, stroke, text) in [
            (&mut w.inactive, p.raised, Color32::TRANSPARENT, p.text),
            (&mut w.hovered, p.raised_hover, p.line_strong, p.text_strong),
            (&mut w.active, p.select, p.line_strong, p.text_strong),
            (&mut w.open, p.raised_hover, p.line_strong, p.text_strong),
        ] {
            state.weak_bg_fill = fill;
            state.bg_fill = fill;
            state.bg_stroke = Stroke::new(1.0, stroke);
            state.fg_stroke = Stroke::new(1.0, text);
            state.corner_radius = CornerRadius::same(5);
            state.expansion = 0.0;
        }
    }
}

pub fn body(size: f32) -> FontId {
    FontId::proportional(size)
}

pub fn strong_family() -> FontFamily {
    FontFamily::Name(STRONG_FAMILY.into())
}

pub fn strong(size: f32) -> FontId {
    FontId::new(size, strong_family())
}

pub fn tint(color: Color32, alpha: f32) -> Color32 {
    color.gamma_multiply(alpha)
}

fn system_font_dir() -> Option<PathBuf> {
    if cfg!(target_os = "windows") {
        std::env::var_os("WINDIR").map(|root| Path::new(&root).join("Fonts"))
    } else if cfg!(target_os = "macos") {
        Some(PathBuf::from("/System/Library/Fonts"))
    } else {
        Some(PathBuf::from("/usr/share/fonts"))
    }
}

fn fonts(typeface: &Typeface) -> FontDefinitions {
    let mut defs = FontDefinitions::default();
    let fallback = defs
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    let dir = system_font_dir().unwrap_or_default();

    let mut load = |sources: &[FontSource], prefix: &str| {
        let mut names = Vec::new();
        for (i, source) in sources.iter().enumerate() {
            let Ok(bytes) = std::fs::read(dir.join(&source.file)) else {
                continue;
            };
            let mut tweak = FontTweak::default();
            tweak.y_offset_factor += source.lowered;
            if let Some(weight) = source.weight {
                tweak.coords = VariationCoords::new([(b"wght", weight)]);
            }
            let name = format!("{prefix}-{i}");
            defs.font_data.insert(
                name.clone(),
                FontData::from_owned(bytes).tweak(tweak).into(),
            );
            names.push(name);
        }
        names
    };
    let mut regular = load(&typeface.regular, "regular");
    let mut heavy = load(&typeface.strong, "strong");

    defs.font_data.insert(
        "icons".into(),
        FontData::from_static(include_bytes!("../assets/Phosphor.ttf"))
            .tweak(FontTweak {
                y_offset_factor: -0.065,
                ..Default::default()
            })
            .into(),
    );
    regular.extend(fallback.iter().cloned());
    heavy.extend(fallback);
    regular.push("icons".into());
    heavy.push("icons".into());
    defs.families.insert(FontFamily::Proportional, regular);
    defs.families
        .insert(FontFamily::Name(STRONG_FAMILY.into()), heavy);
    defs
}
