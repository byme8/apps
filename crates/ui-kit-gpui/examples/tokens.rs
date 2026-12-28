use gpui::Rgba;
use ui_kit_gpui::diff_view::DiffFills;
use ui_kit_gpui::suite;
use ui_kit_gpui::syntax::SyntaxColors;
use ui_kit_gpui::theme::{Palette, radius, space, stroke, text};

macro_rules! listed {
    ($from:expr, $($name:ident)*) => {
        vec![$((stringify!($name), css($from.$name))),*]
    };
}

macro_rules! sized {
    ($from:ident, $($name:ident)*) => {
        vec![$((stringify!($name), $from::$name.to_string())),*]
    };
}

type Named = Vec<(&'static str, String)>;

fn css(Rgba { r, g, b, a }: Rgba) -> String {
    let [r, g, b] = [r, g, b].map(|part| (part * 255.0).round() as u8);
    if a >= 1.0 {
        return format!("\"#{r:02x}{g:02x}{b:02x}\"");
    }
    let a = (a * 1000.0).round() / 1000.0;
    format!("\"rgb({r} {g} {b} / {a})\"")
}

fn colors(palette: Palette) -> Named {
    listed!(palette, canvas sidebar panel popover raised raised_hover line line_strong select
        select_text text text_dim text_strong accent primary danger danger_text stop success
        modified asking icon icon_dim on_fill control control_hover control_active control_line)
}

fn syntax(colors: SyntaxColors) -> Named {
    listed!(colors, keyword ty function string number constant comment variable parameter property
        operator punctuation attribute tag escape)
}

fn fills(DiffFills { line, word, .. }: DiffFills) -> Named {
    vec![("line", line.to_string()), ("word", word.to_string())]
}

fn group(name: &str, tokens: Named) -> String {
    let lines = tokens
        .into_iter()
        .map(|(token, value)| format!("    \"{}\": {value}", token.to_lowercase()));
    format!(
        "  \"{name}\": {{\n{}\n  }}",
        lines.collect::<Vec<_>>().join(",\n")
    )
}

fn main() {
    let groups = [
        group("light", colors(suite::LIGHT)),
        group("dark", colors(suite::DARK)),
        group("syntax_light", syntax(SyntaxColors::LIGHT)),
        group("syntax_dark", syntax(SyntaxColors::DARK)),
        group("diff_light", fills(DiffFills::LIGHT)),
        group("diff_dark", fills(DiffFills::DARK)),
        group(
            "text",
            sized!(text, SCREEN_TITLE HEADING SECTION BODY MONOSPACE SMALL READING CONTROL
                LINE_CONTROL LINE_BODY LINE_SMALL LINE_READING),
        ),
        group(
            "space",
            sized!(space, EDGE ITEM_X ITEM_Y BUTTON_PAD_X CONTROL_PAD_X CONTROL_HEIGHT
                WIDE_BUTTON_HEIGHT ROW_INSET_X GUTTER CARD_PAD WINDOW_MARGIN INSET_PAD INSET_PAD_Y),
        ),
        group(
            "radius",
            sized!(radius, ROW BUTTON FIELD CARD MENU TIP DIALOG COMPOSER INSET MARK),
        ),
        group("stroke", sized!(stroke, HAIRLINE BOLD)),
    ];
    println!("{{\n{}\n}}", groups.join(",\n"));
}
