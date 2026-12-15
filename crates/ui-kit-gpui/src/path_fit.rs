use gpui::{
    App, Bounds, Div, ElementId, Pixels, Role, SharedString, Stateful, TextAlign, Window, canvas,
    div, prelude::*,
};
use unicode_segmentation::UnicodeSegmentation;

use crate::widgets::{labelled_as, tip};

const ELLIPSIS: &str = "\u{2026}";

pub fn path_text(id: impl Into<ElementId>, path: impl Into<SharedString>) -> Stateful<Div> {
    let path = path.into();
    let shown = path.clone();
    labelled_as(div().id(id), Role::Label, path.clone())
        .relative()
        .min_w_0()
        .overflow_hidden()
        .whitespace_nowrap()
        .hoverable_tooltip(tip(path))
        .child(" ")
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, (), window, cx| paint_fitted(&shown, bounds, window, cx),
            )
            .absolute()
            .inset_0(),
        )
}

fn paint_fitted(text: &str, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
    let style = window.text_style();
    let font_size = style.font_size.to_pixels(window.rem_size());
    let line_height = window.line_height();
    let fitted = {
        let system = window.text_system();
        fit(text, bounds.size.width, |s| {
            system
                .shape_line(
                    SharedString::from(s.to_owned()),
                    font_size,
                    &[style.to_run(s.len())],
                    None,
                )
                .width
        })
    };
    let run = style.to_run(fitted.len());
    let line = window
        .text_system()
        .shape_line(fitted.into(), font_size, &[run], None);
    line.paint(
        bounds.origin,
        line_height,
        TextAlign::Left,
        None,
        window,
        cx,
    )
    .ok();
}

pub fn fit(text: &str, width: Pixels, mut measure: impl FnMut(&str) -> Pixels) -> String {
    if measure(text) <= width {
        return text.to_owned();
    }
    if let Some(sep) = text.rfind(['/', '\\']) {
        let (dir, name) = text.split_at(sep);
        if let Some(dir) = shrink_middle(dir, width, |cut| measure(&format!("{cut}{name}"))) {
            return dir + name;
        }
    }
    shrink_middle(text, width, &mut measure).unwrap_or_else(|| ELLIPSIS.to_owned())
}

fn shrink_middle(
    text: &str,
    width: Pixels,
    mut measure: impl FnMut(&str) -> Pixels,
) -> Option<String> {
    let graphemes: Vec<&str> = text.graphemes(true).collect();
    let cut = |kept: usize| {
        let head = graphemes[..kept.div_ceil(2)].concat();
        let tail = graphemes[graphemes.len() - kept / 2..].concat();
        format!("{head}{ELLIPSIS}{tail}")
    };
    if measure(&cut(0)) > width {
        return None;
    }
    let (mut fits, mut over) = (0, graphemes.len());
    while over - fits > 1 {
        let mid = (fits + over) / 2;
        if measure(&cut(mid)) <= width {
            fits = mid;
        } else {
            over = mid;
        }
    }
    Some(cut(fits))
}
