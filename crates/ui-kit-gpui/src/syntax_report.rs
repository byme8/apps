use crate::syntax::{SyntaxColors, SyntaxRole};
use crate::theme::{Palette, contrast};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RoleContrast {
    pub role: SyntaxRole,
    pub on_canvas: f32,
    pub on_panel: f32,
    pub min: f32,
}

impl RoleContrast {
    pub fn lowest(&self) -> (f32, &'static str) {
        if self.on_panel <= self.on_canvas {
            (self.on_panel, "panel")
        } else {
            (self.on_canvas, "canvas")
        }
    }

    pub fn passes(&self) -> bool {
        self.lowest().0 >= self.min
    }
}

pub fn contrast_report(colors: &SyntaxColors, palette: &Palette) -> Vec<RoleContrast> {
    SyntaxRole::ALL
        .into_iter()
        .filter(|role| *role != SyntaxRole::Plain)
        .map(|role| {
            let color = colors.color(role, palette.text);
            RoleContrast {
                role,
                on_canvas: contrast(color, palette.canvas),
                on_panel: contrast(color, palette.panel),
                min: role.min_contrast(),
            }
        })
        .collect()
}

#[cfg(test)]
#[path = "syntax_report_tests.rs"]
mod tests;
