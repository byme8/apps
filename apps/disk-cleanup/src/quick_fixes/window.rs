use std::path::PathBuf;

use gpui::{App, Bounds, DisplayId, TitlebarOptions, WindowBounds, WindowOptions, px, size};

use super::{Category, DockerKind, Finding, Source, Target};

pub fn options(display: Option<DisplayId>, cx: &App) -> WindowOptions {
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
            display,
            size(px(840.0), px(680.0)),
            cx,
        ))),
        window_min_size: Some(size(px(520.0), px(360.0))),
        titlebar: Some(TitlebarOptions {
            title: Some("Quick Fixes".into()),
            ..Default::default()
        }),
        ..Default::default()
    }
}

pub(super) fn fixture_finding(index: usize, category: &Category) -> Finding {
    let inert = || Target::Cache {
        home: PathBuf::new(),
        paths: Vec::new(),
    };
    match category.source {
        Source::Docker(DockerKind::Images) => {
            Finding::measured("4.2 GB total · 3 dangling".into(), Some(inert()))
        }
        Source::Docker(DockerKind::BuildCache) => {
            Finding::unavailable("Could not locate the local Docker socket.")
        }
        #[cfg(target_os = "macos")]
        Source::Runtimes => Finding::measured("3 available".into(), None),
        Source::Cache(_) | Source::Pnpm => {
            let bytes = 1_250_000_000u64 / (index as u64 + 1);
            Finding::measured(crate::ops::format_size(bytes), Some(inert()))
        }
    }
}
