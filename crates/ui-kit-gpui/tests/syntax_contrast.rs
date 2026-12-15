use ui_kit_gpui::suite;
use ui_kit_gpui::syntax::{SyntaxColors, SyntaxRole};
use ui_kit_gpui::theme::{self, Palette};

fn check(mode: &str, colors: &SyntaxColors, p: &Palette) {
    for role in SyntaxRole::ALL {
        let color = colors.color(role, p.text);
        for (surface, bg) in [("canvas", p.canvas), ("panel", p.panel)] {
            let ratio = theme::contrast(color, bg);
            let need = role.min_contrast();
            assert!(
                ratio >= need,
                "{mode} {} on {surface}: {ratio:.2}, needs >= {need}",
                role.name()
            );
        }
    }
}

#[test]
fn every_role_is_readable_on_canvas_and_panel_in_dark() {
    // TEST_POINT: guards the syntax colour table; a retuned colour or surface must keep 4.5:1 (comments 3:1).
    check("dark", &SyntaxColors::DARK, &suite::DARK);
}

#[test]
fn every_role_is_readable_on_canvas_and_panel_in_light() {
    check("light", &SyntaxColors::LIGHT, &suite::LIGHT);
}

#[test]
fn only_comments_get_the_relaxed_threshold() {
    for role in SyntaxRole::ALL {
        let expected = if role == SyntaxRole::Comment {
            3.0
        } else {
            4.5
        };
        assert_eq!(role.min_contrast(), expected, "{}", role.name());
    }
}

#[test]
fn plain_role_uses_the_text_colour_it_is_given() {
    let text = suite::DARK.text;
    assert_eq!(SyntaxColors::DARK.color(SyntaxRole::Plain, text), text);
}
