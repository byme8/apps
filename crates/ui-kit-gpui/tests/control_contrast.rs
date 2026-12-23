use gpui::Rgba;
use ui_kit_gpui::suite;
use ui_kit_gpui::theme::{self, Fills, Palette};
use ui_kit_gpui::widgets::{DisabledFill, hovered_fill, pressed_fill};

const TEXT_MIN: f32 = 4.5;
const DISABLED_MIN: f32 = 3.0;
const MENU_EDGE_MIN: f32 = 1.2;

fn over(fg: Rgba, bg: Rgba) -> Rgba {
    theme::lerp(bg, fg, theme::DISABLED_ALPHA)
}

fn need(mode: &str, what: &str, ratio: f32, min: f32) {
    assert!(ratio >= min, "{mode} {what}: {ratio:.2}, needs >= {min}");
}

fn check(mode: &str, p: &Palette) {
    for (name, rest, off) in [
        ("quiet", p.text_dim, p.text_dim),
        ("icon", p.icon, p.icon),
        ("outlined", p.text, p.text_dim),
    ] {
        need(
            mode,
            &format!("{name} rest on panel"),
            theme::contrast(rest, p.panel),
            TEXT_MIN,
        );
        need(
            mode,
            &format!("{name} rest on canvas"),
            theme::contrast(rest, p.canvas),
            TEXT_MIN,
        );
        for (state, bg) in [("hover", p.control_hover), ("pressed", p.control_active)] {
            need(
                mode,
                &format!("{name} {state}"),
                theme::contrast(p.text_strong, bg),
                TEXT_MIN,
            );
        }
        let dimmed = over(off, p.panel);
        need(
            mode,
            &format!("{name} disabled on panel"),
            theme::contrast(dimmed, p.panel),
            DISABLED_MIN,
        );
    }
    for (name, fill) in [("primary", p.primary), ("destructive", p.danger)] {
        need(
            mode,
            &format!("{name} rest"),
            theme::contrast(p.on_fill, fill),
            TEXT_MIN,
        );
        let hovered = hovered_fill(fill, p.on_fill, p.canvas);
        need(
            mode,
            &format!("{name} hover"),
            theme::contrast(p.on_fill, hovered),
            TEXT_MIN,
        );
        let pressed = pressed_fill(fill, p.on_fill);
        need(
            mode,
            &format!("{name} pressed"),
            theme::contrast(p.on_fill, pressed),
            TEXT_MIN,
        );
    }
    let off = DisabledFill::of(p);
    for (surface, behind) in [("panel", p.panel), ("canvas", p.canvas)] {
        let f = over(off.fill, behind);
        let t = over(off.label, f);
        let ratio = theme::contrast(t, f);
        println!("{mode} disabled primary label on {surface}: {ratio:.2}");
        need(
            mode,
            &format!("disabled primary label on {surface}"),
            ratio,
            DISABLED_MIN,
        );
        for (name, fill) in [("primary", p.primary), ("destructive", p.danger)] {
            let apart = theme::contrast(f, fill);
            println!("{mode} disabled {name} fill vs enabled on {surface}: {apart:.2}");
            need(
                mode,
                &format!("disabled {name} fill apart from enabled on {surface}"),
                apart,
                DISABLED_MIN,
            );
        }
    }
}

#[test]
fn disabled_primary_drops_its_action_fill() {
    // TEST_POINT: a disabled primary at reduced opacity read as enabled in light; it must not carry the primary or danger fill.
    for p in [&suite::DARK, &suite::LIGHT] {
        let off = DisabledFill::of(p);
        for fill in [p.primary, p.danger] {
            assert_ne!(off.fill, fill);
        }
        assert_eq!(off.label, p.text_dim);
    }
}

#[test]
fn menu_edge_stands_off_the_window() {
    // TEST_POINT: the menu edge is as soft as T3 Code's by the user's choice; it must still be told from the menu's surface and from the window behind it.
    for (mode, p, outline) in [
        ("dark", &suite::DARK, Fills::DARK.menu_edge),
        ("light", &suite::LIGHT, Fills::LIGHT.menu_edge),
    ] {
        let edge = theme::lerp(p.popover, p.line_strong, outline);
        for (what, beside) in [("its surface", p.popover), ("the window", p.canvas)] {
            let ratio = theme::contrast(edge, beside);
            println!("{mode} menu edge against {what}: {ratio:.2}");
            need(
                mode,
                &format!("menu edge against {what}"),
                ratio,
                MENU_EDGE_MIN,
            );
        }
    }
}

#[test]
fn every_button_state_is_readable_in_dark() {
    // TEST_POINT: guards the button state colours; a retuned palette or state token must keep 4.5:1 on text and 3:1 disabled.
    check("dark", &suite::DARK);
}

#[test]
fn every_button_state_is_readable_in_light() {
    check("light", &suite::LIGHT);
}
