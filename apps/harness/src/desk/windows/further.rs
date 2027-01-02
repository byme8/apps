use super::Window;
use crate::desk::{Desk, QuitBy, WindowName};
use crate::link::intent::Intent;
use crate::link::outlet::further::{Further, Shows};
use crate::thread::ThreadId;

impl Desk {
    pub(in crate::desk) fn open_further(&mut self, name: WindowName) {
        if self.window(name).is_none() {
            self.windows.push(Window::new(name));
        }
        self.host.open(name);
    }

    pub(in crate::desk) fn intend_in_further(&mut self, name: WindowName, intent: Intent) {
        let is_console = name == WindowName::Console;
        match intent {
            Intent::Again => self.show_all_again(name),
            _ if self.leaving.is_some() => {}
            Intent::Settings { act } if !is_console => self.intend_settings(act),
            Intent::Device(answer) => self.device_answered(&answer),
            Intent::Console { act } if is_console => self.intend_console(act),
            Intent::Paste if is_console => self.host.paste(name),
            Intent::CopyText { text } => self.host.copy(text),
            Intent::OpenLink { url } => self.follow_link(name, &url),
            Intent::CloseWindow => self.host.close(name),
            Intent::Quit => self.quit(QuitBy::User),
            _ => {}
        }
    }

    pub(in crate::desk) fn closed(&mut self, name: WindowName) {
        if name != WindowName::Main {
            self.windows.retain(|window| window.name != name);
        }
    }

    pub(in crate::desk) fn show_further(&self, name: WindowName, outlet: &mut Further) -> bool {
        let appearance = self.follower.appearance();
        let device = self.device_question();
        if name == WindowName::Console {
            outlet.show(appearance, &device, &Shows::Console(self.console_shown()))
        } else {
            outlet.show(
                appearance,
                &device,
                &Shows::Settings(&self.settings_shown()),
            )
        }
    }

    pub(super) fn view_changed(&mut self, name: WindowName, left: Option<ThreadId>) {
        self.close_large(name);
        self.box_left(name, left);
    }

    pub(super) fn shows_anew(&mut self, name: WindowName) {
        self.unwatch_terminals(name);
        self.box_shown_again(name);
    }
}
