use gpui::{AnyElement, Context, Rgba, Window, div, prelude::*, px};
use ui_kit_gpui::diff_view::DiffFills;
use ui_kit_gpui::theme::{self, Palette, SyntaxColors, SyntaxRole, palette, radius, syntax, text};

use crate::Showcase;
use crate::app_theme::{LIGHT_PALETTE, PALETTE};
use crate::page::{block, caption, page};

const NAME_WIDTH: f32 = 128.0;
const CELL_WIDTH: f32 = 50.0;
const MONO: &str = "Cascadia Mono";

#[derive(Default)]
pub struct Demo;

const BACKGROUNDS: [&str; 6] = ["canvas", "panel", "+ line", "- line", "+ word", "- word"];

fn backgrounds(p: &Palette, f: DiffFills) -> [Rgba; 6] {
    let over = |c: Rgba, a: f32| theme::lerp(p.canvas, Rgba { a: 1.0, ..c }, a);
    [
        p.canvas,
        p.panel,
        over(p.success, f.line),
        over(p.danger, f.line),
        over(p.success, f.word),
        over(p.danger, f.word),
    ]
}

fn ratio_cell(r: f32, min: f32) -> AnyElement {
    let p = palette();
    let color = if r >= min { p.text } else { p.danger };
    div()
        .flex_none()
        .w(px(CELL_WIDTH))
        .text_size(px(text::SMALL))
        .text_color(color)
        .child(format!("{r:.2}"))
        .into_any_element()
}

fn table(
    title: &str,
    p: &'static Palette,
    colors: &'static SyntaxColors,
    fills: DiffFills,
) -> AnyElement {
    let bgs = backgrounds(p, fills);
    let head = div()
        .flex()
        .child(caption("role").flex_none().w(px(NAME_WIDTH)))
        .children(
            BACKGROUNDS
                .iter()
                .map(|b| caption(*b).flex_none().w(px(CELL_WIDTH))),
        );
    let rows = SyntaxRole::ALL.iter().map(|&role| {
        let fg = colors.color(role, p.text);
        div()
            .flex()
            .items_center()
            .h(px(22.0))
            .child(
                div().flex().flex_none().w(px(NAME_WIDTH)).child(
                    div()
                        .px(px(6.0))
                        .text_size(px(text::MONOSPACE))
                        .rounded(px(radius::MARK))
                        .bg(p.canvas)
                        .text_color(fg)
                        .font_family(MONO)
                        .child(role.name()),
                ),
            )
            .children(
                bgs.iter()
                    .map(|&bg| ratio_cell(theme::contrast(fg, bg), role.min_contrast())),
            )
    });
    div()
        .flex()
        .flex_col()
        .gap(px(2.0))
        .child(
            div()
                .text_color(palette().text_strong)
                .font_weight(theme::STRONG)
                .child(title.to_owned()),
        )
        .child(head)
        .children(rows)
        .into_any_element()
}

type Line = &'static [(&'static str, SyntaxRole)];

const SAMPLE: [Line; 9] = {
    use SyntaxRole::*;
    [
        &[("// Counts the commits reachable from a branch.", Comment)],
        &[
            ("#[derive", Attribute),
            ("(", Punctuation),
            ("Debug", Type),
            (")]", Punctuation),
        ],
        &[
            ("pub struct ", Keyword),
            ("Branch", Type),
            (" { ", Punctuation),
            ("name", Property),
            (": ", Punctuation),
            ("String", Type),
            (" }", Punctuation),
        ],
        &[("", Plain)],
        &[
            ("fn ", Keyword),
            ("count", Function),
            ("(", Punctuation),
            ("branch", Parameter),
            (": &", Operator),
            ("Branch", Type),
            (", ", Punctuation),
            ("limit", Parameter),
            (": ", Punctuation),
            ("u32", Type),
            (") -> ", Operator),
            ("usize", Type),
            (" {", Punctuation),
        ],
        &[
            ("    let ", Keyword),
            ("label", Variable),
            (" = ", Operator),
            ("format!", Attribute),
            ("(", Punctuation),
            ("\"{}", String),
            ("\\n", Escape),
            ("\"", String),
            (", ", Punctuation),
            ("branch", Parameter),
            (".", Punctuation),
            ("name", Property),
            (");", Punctuation),
        ],
        &[
            ("    if ", Keyword),
            ("limit", Parameter),
            (" > ", Operator),
            ("4096", Number),
            (" { ", Punctuation),
            ("return ", Keyword),
            ("MAX_COUNT", Constant),
            ("; }", Punctuation),
        ],
        &[
            ("    ", Plain),
            ("label", Variable),
            (".", Punctuation),
            ("len", Function),
            ("()", Punctuation),
            (" + ", Operator),
            ("<branch/>", Tag),
        ],
        &[("}", Punctuation)],
    ]
};

fn code_line(spans: Line, bg: Option<Rgba>) -> AnyElement {
    div()
        .flex()
        .h(px(text::LINE_BODY))
        .px(px(8.0))
        .when_some(bg, |d, bg| d.bg(bg))
        .children(
            spans
                .iter()
                .map(|&(t, role)| div().text_color(syntax(role)).child(t)),
        )
        .into_any_element()
}

fn sample() -> AnyElement {
    let p = palette();
    let fills = DiffFills::active();
    let tint = |c: Rgba, a: f32| theme::lerp(p.canvas, Rgba { a: 1.0, ..c }, a);
    let lines = SAMPLE.iter().enumerate().map(|(i, &line)| {
        let bg = match i {
            5 => Some(tint(p.danger, fills.line)),
            6 => Some(tint(p.success, fills.line)),
            _ => None,
        };
        code_line(line, bg)
    });
    div()
        .w_full()
        .py(px(8.0))
        .rounded(px(radius::INSET))
        .bg(p.canvas)
        .font_family(MONO)
        .text_size(px(text::MONOSPACE))
        .children(lines)
        .into_any_element()
}

pub fn page_view(_: &mut Showcase, _: &mut Window, _: &mut Context<Showcase>) -> AnyElement {
    page(
        "Syntax",
        "Token colours for highlighted code, one per role, in both modes. Ratios are measured at run time; \
         diff backgrounds are the diff view's fills over canvas.",
    )
    .child(block("Sample", Some("built by hand from roles; lines 6 and 7 sit on the removed and added fills"), sample()))
    .child(block(
        "Contrast",
        Some("text needs 4.5:1, comments 3:1; red is below"),
        div()
            .flex()
            .flex_col()
            .gap(px(20.0))
            .child(table("Dark", &PALETTE, &SyntaxColors::DARK, DiffFills::DARK))
            .child(table("Light", &LIGHT_PALETTE, &SyntaxColors::LIGHT, DiffFills::LIGHT)),
    ))
    .into_any_element()
}
