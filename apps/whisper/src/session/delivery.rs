use crate::platform::{ClipboardAccess, ClipboardSnapshot, FocusProbe, FocusedElement, Paster};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DeliveryOutcome {
    Pasted { clipboard_restored: bool },
    Blocked { reason: String },
    Failed { reason: String },
}

#[must_use]
pub struct PendingRestore {
    snapshot: Option<ClipboardSnapshot>,
}

impl PendingRestore {
    pub fn finish(self, paster: &dyn Paster) -> DeliveryOutcome {
        let clipboard_restored = self
            .snapshot
            .is_some_and(|snapshot| paster.restore(&snapshot));
        DeliveryOutcome::Pasted { clipboard_restored }
    }
}

fn preflight(focus: &dyn FocusProbe, accessibility_granted: bool) -> Result<(), String> {
    if !accessibility_granted {
        return Err("Accessibility permission is missing, so the text was not pasted.".to_owned());
    }
    if focus.secure_input_enabled() {
        return Err("Secure input is on, so the text was not pasted.".to_owned());
    }
    if focus.focused_element() == FocusedElement::None {
        return Err("No text field has focus, so the text was not pasted.".to_owned());
    }
    Ok(())
}

pub fn deliver(
    text: &str,
    paster: &dyn Paster,
    focus: &dyn FocusProbe,
    accessibility_granted: bool,
) -> Result<PendingRestore, DeliveryOutcome> {
    preflight(focus, accessibility_granted)
        .map_err(|reason| DeliveryOutcome::Blocked { reason })?;
    let snapshot = match paster.access() {
        ClipboardAccess::AlwaysAllow => paster.snapshot(),
        ClipboardAccess::Restricted => None,
    };
    paster
        .write(text)
        .map_err(|error| DeliveryOutcome::Failed {
            reason: format!("Could not write to the clipboard: {error}"),
        })?;
    paster.paste().map_err(|error| DeliveryOutcome::Failed {
        reason: format!("Could not paste: {error}"),
    })?;
    Ok(PendingRestore { snapshot })
}
