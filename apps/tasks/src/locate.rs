use gpui::{Context, Window};

use crate::keys::OpenLocation;
use crate::model::RowKey;
use crate::sample::Identity;
use crate::shell::{Shell, Tone};

const NO_PATH: &str = "Could not open the location: the executable path is not available.";

impl Shell {
    pub fn open_location(&mut self, id: Identity, cx: &mut Context<Self>) {
        let Some(p) = self.model.process(id) else {
            return;
        };
        let (name, exe) = (p.name.clone(), p.exe.clone());
        self.event = Some(if exe.is_empty() {
            (NO_PATH.into(), Tone::Danger)
        } else {
            match self.effects.open_location(&exe) {
                Ok(()) => (format!("Opened the location of {name}.").into(), Tone::Text),
                Err(reason) => (
                    format!("Could not open the location: {reason}.").into(),
                    Tone::Danger,
                ),
            }
        });
        cx.notify();
    }

    pub fn on_open_location(
        &mut self,
        _: &OpenLocation,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(RowKey::Process(_, id)) = self.selected_key_live(window) {
            self.open_location(id, cx);
        }
    }
}
