use std::ffi::OsString;
use std::path::PathBuf;

use gpui::{Context, Window};

use super::shell::Shell;

#[derive(Default)]
pub struct Launch {
    pub path: Option<PathBuf>,
    pub compare: Option<(String, String)>,
    pub select: Option<String>,
}

impl Launch {
    pub fn from_args(args: impl IntoIterator<Item = OsString>) -> Self {
        let mut launch = Launch::default();
        let mut args = args.into_iter();
        while let Some(arg) = args.next() {
            match arg.to_str() {
                Some("--compare") => {
                    let a = args.next().and_then(|a| a.into_string().ok());
                    let b = args.next().and_then(|b| b.into_string().ok());
                    launch.compare = a.zip(b);
                }
                Some("--select") => {
                    launch.select = args.next().and_then(|s| s.into_string().ok());
                }
                Some(flag) if flag.starts_with("--") => {}
                _ => {
                    launch.path.get_or_insert(PathBuf::from(arg));
                }
            }
        }
        launch
    }
}

impl Shell {
    pub fn apply_launch(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.repo.is_none() || self.compare.is_none() {
            return;
        }
        let Some((a, b)) = self.launch.compare.take() else {
            return;
        };
        self.open_compare(a, b, window, cx);
        let Some(compare) = self.compare.clone() else {
            return;
        };
        cx.observe(&compare, |shell, compare, cx| {
            let Some(path) = shell.launch.select.clone() else {
                return;
            };
            if compare.update(cx, |view, cx| view.select_path(&path, cx)) {
                shell.launch.select = None;
            }
        })
        .detach();
        compare.update(cx, |_, cx| cx.notify());
    }
}
