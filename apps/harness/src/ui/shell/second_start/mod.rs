use gpui::{Context, Window};

use super::Shell;
use crate::instance::Wants;

impl Shell {
    pub(super) fn follow_second_starts(&mut self, window: &Window, cx: &mut Context<Self>) {
        let Some(requests) = self.store.requests() else {
            return;
        };
        cx.spawn_in(window, async move |shell, cx| {
            while let Ok(asked) = requests.recv_async().await {
                let answered = shell.update_in(cx, |shell, window, cx| {
                    if shell.leaving.is_none() && asked.is_awaited() {
                        shell.answer_second_start(&asked.wants, window, cx);
                        asked.done();
                    }
                });
                if answered.is_err() {
                    return;
                }
            }
        })
        .detach();
    }

    fn answer_second_start(&mut self, wants: &Wants, window: &mut Window, cx: &mut Context<Self>) {
        if let Wants::Window {
            folder: Some(folder),
        } = wants
        {
            self.restore(Some(folder), cx);
            self.choose_harnesses(cx);
            self.equip_all(cx);
            self.refresh(cx);
        }
        #[cfg(target_os = "macos")]
        if let Some(native) = crate::macos::native_window::NativeWindow::of(window) {
            native.restore();
        }
        window.activate_window();
        cx.activate(true);
    }
}
