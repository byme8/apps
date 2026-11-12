use egui::{
    Align2, Button, Color32, Galley, Grid, Painter, Pos2, Rect, Response, RichText, Role, Sense,
    Shape, Stroke, StrokeKind, Ui, Vec2, Widget, WidgetInfo, pos2, vec2,
};

use crate::theme::{Theme, body, strong, strong_family};

pub fn strong_text(text: impl Into<String>, size: f32) -> RichText {
    RichText::new(text).font(strong(size)).strong()
}

pub fn primary_button<'a>(label: impl Into<String>, fill: Color32, ink: Color32) -> Button<'a> {
    let text = RichText::new(label).family(strong_family()).color(ink);
    Button::new(text).fill(fill)
}

pub const ICON_SIZE: f32 = 17.0;
pub const ICON_BUTTON: Vec2 = vec2(36.0, 28.0);

pub struct IconButton<'a> {
    glyph: &'a str,
    color: Option<Color32>,
}

pub fn icon_button(glyph: &str, color: Option<Color32>) -> IconButton<'_> {
    IconButton { glyph, color }
}

impl Widget for IconButton<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let (rect, response) = ui.allocate_exact_size(ICON_BUTTON, Sense::click());
        response.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), self.glyph));
        if ui.is_rect_visible(rect) {
            let style = ui.style();
            let visuals = if ui.is_enabled() {
                style.interact(&response)
            } else {
                &style.visuals.widgets.inactive
            };
            ui.painter().rect(
                rect,
                visuals.corner_radius,
                visuals.weak_bg_fill,
                visuals.bg_stroke,
                StrokeKind::Inside,
            );
            let ink = self.color.unwrap_or(visuals.text_color());
            ui.painter().text(
                rect.center(),
                Align2::CENTER_CENTER,
                self.glyph,
                body(ICON_SIZE),
                ink,
            );
        }
        response
    }
}

pub mod glyph {
    pub const ARROWS_OUT_HORIZONTAL: &str = "\u{E534}";
    pub const CARET_DOWN: &str = "\u{E136}";
    pub const CARET_UP: &str = "\u{E13C}";
    pub const CROP: &str = "\u{E1D4}";
    pub const EXPORT: &str = "\u{EAF0}";
    pub const FILE_PLUS: &str = "\u{E236}";
    pub const FLOPPY_DISK: &str = "\u{E248}";
    pub const FOLDER_OPEN: &str = "\u{E256}";
    pub const HEADPHONES: &str = "\u{E2A6}";
    pub const IMPORT: &str = "\u{E428}";
    pub const MAGNET: &str = "\u{E680}";
    pub const MICROPHONE: &str = "\u{E326}";
    pub const PLAY: &str = "\u{E3D0}";
    pub const RECORD: &str = "\u{E3EE}";
    pub const REDO: &str = "\u{E08C}";
    pub const SCISSORS: &str = "\u{EAE0}";
    pub const SPEAKER_HIGH: &str = "\u{E44A}";
    pub const SPEAKER_MUTED: &str = "\u{E458}";
    pub const SPLIT_HORIZONTAL: &str = "\u{E872}";
    pub const STOP: &str = "\u{E46C}";
    pub const TRASH: &str = "\u{E4A6}";
    pub const UNDO: &str = "\u{E08A}";
    pub const X: &str = "\u{E4F6}";
    pub const ZOOM_IN: &str = "\u{E310}";
    pub const ZOOM_OUT: &str = "\u{E30E}";
}

pub fn big_value(ui: &mut Ui, number: &str, unit: &str, number_size: f32, unit_size: f32) {
    let theme = Theme::of(ui.ctx());
    let palette = &theme.palette;
    let painter = ui.painter().clone();
    let number =
        painter.layout_no_wrap(number.to_owned(), strong(number_size), palette.text_strong);
    let unit = painter.layout_no_wrap(unit.to_owned(), body(unit_size), palette.text_dim);
    let baseline = |galley: &Galley| {
        let first = galley.rows.first().and_then(|row| row.glyphs.first());
        first.map_or(0.0, |glyph| glyph.pos.y)
    };
    let gap = number_size * 0.16;
    let width = number.size().x + gap + unit.size().x;
    let (rect, _) = ui.allocate_exact_size(vec2(width, number.size().y), Sense::hover());
    let unit_at = rect.min + vec2(number.size().x + gap, baseline(&number) - baseline(&unit));
    painter.galley(rect.min, number, palette.text_strong);
    painter.galley(unit_at, unit, palette.text_dim);
}

pub struct ValueUnit<'a> {
    pub number: &'a str,
    pub unit: &'a str,
    pub number_color: Color32,
    pub unit_color: Color32,
    pub unit_slot: f32,
}

impl ValueUnit<'_> {
    pub fn paint(&self, painter: &Painter, right_center: Pos2) -> f32 {
        painter.text(
            right_center - vec2(self.unit_slot - 5.0, 0.0),
            Align2::LEFT_CENTER,
            self.unit,
            body(12.0),
            self.unit_color,
        );
        let drawn = painter.text(
            right_center - vec2(self.unit_slot, 0.0),
            Align2::RIGHT_CENTER,
            self.number,
            body(13.0),
            self.number_color,
        );
        self.unit_slot + drawn.width()
    }
}

pub fn meter(painter: &Painter, rect: Rect, frac: f32, color: Color32) {
    painter.rect_filled(rect, 2.0, Theme::of(painter.ctx()).palette.raised);
    let frac = frac.clamp(0.0, 1.0);
    if frac > 0.0 {
        let fill = Rect::from_min_size(
            rect.min,
            vec2((rect.width() * frac).max(2.0), rect.height()),
        );
        painter.rect_filled(fill, 2.0, color);
    }
}

pub fn outline(painter: &Painter, rect: Rect, radius: f32, color: Color32) {
    painter.rect_stroke(rect, radius, Stroke::new(1.0, color), StrokeKind::Inside);
}

pub fn key_legend(ui: &mut Ui, id_salt: &str, keys: &[(&str, &str)]) {
    let theme = Theme::of(ui.ctx());
    let palette = &theme.palette;
    let grid = Grid::new(id_salt)
        .num_columns(2)
        .min_row_height(15.0)
        .spacing([14.0, 3.0]);
    grid.show(ui, |ui| {
        for (key, does) in keys {
            ui.label(RichText::new(*key).small().color(palette.text));
            ui.label(RichText::new(*does).small().color(palette.text_dim));
            ui.end_row();
        }
    });
}

pub mod icons {
    use super::*;

    pub fn folder(painter: &Painter, center: Pos2) {
        let color = Theme::of(painter.ctx()).palette.icon;
        let body = Rect::from_center_size(center + vec2(0.0, 1.0), vec2(14.0, 9.0));
        let tab = Rect::from_min_size(body.min - vec2(0.0, 2.5), vec2(6.5, 4.0));
        painter.rect_filled(tab, 1.5, color);
        painter.rect_filled(body, 1.5, color);
    }

    pub fn file(painter: &Painter, center: Pos2) {
        let color = Theme::of(painter.ctx()).palette.icon_dim;
        let r = Rect::from_center_size(center, vec2(10.0, 13.0));
        let fold = 3.5;
        let outline = vec![
            r.left_top(),
            pos2(r.right() - fold, r.top()),
            pos2(r.right(), r.top() + fold),
            r.right_bottom(),
            r.left_bottom(),
        ];
        painter.add(Shape::closed_line(outline, Stroke::new(1.2, color)));
    }

    pub fn check_badge(painter: &Painter, center: Pos2, fill: Color32) {
        let ink = Theme::of(painter.ctx()).palette.canvas;
        let r = Rect::from_center_size(center, vec2(13.0, 13.0));
        painter.rect_filled(r, 3.0, fill);
        let c = r.center();
        painter.add(Shape::line(
            vec![
                c + vec2(-3.5, 0.0),
                c + vec2(-1.0, 2.5),
                c + vec2(3.5, -2.5),
            ],
            Stroke::new(1.6, ink),
        ));
    }

    pub fn chevron(painter: &Painter, center: Pos2, color: Color32) {
        painter.add(Shape::line(
            vec![
                center + vec2(-2.0, -4.0),
                center + vec2(2.0, 0.0),
                center + vec2(-2.0, 4.0),
            ],
            Stroke::new(1.3, color),
        ));
    }
}
