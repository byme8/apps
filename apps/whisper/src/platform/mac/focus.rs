use std::ptr::{self, NonNull};

use objc2_app_kit::{NSRunningApplication, NSWorkspace};
use objc2_application_services::{AXError, AXIsProcessTrusted, AXUIElement};
use objc2_core_foundation::{CFBoolean, CFRetained, CFString, CFType};

use crate::platform::{FocusProbe, FocusedElement};

const EDITABLE_ROLES: [&str; 4] = ["AXTextField", "AXTextArea", "AXComboBox", "AXSearchField"];

#[link(name = "Carbon", kind = "framework")]
unsafe extern "C" {
    fn IsSecureEventInputEnabled() -> u8;
}

fn attribute(element: &AXUIElement, name: &str) -> Option<CFRetained<CFType>> {
    let name = CFString::from_str(name);
    let mut value: *const CFType = ptr::null();
    // SAFETY: `value` is a valid out-pointer; on success AX stores a +1 reference in it.
    let error = unsafe { element.copy_attribute_value(&name, NonNull::from(&mut value)) };
    if error != AXError::Success {
        return None;
    }
    // SAFETY: a successful copy hands us ownership of a non-null retained CFType.
    NonNull::new(value.cast_mut()).map(|value| unsafe { CFRetained::from_raw(value) })
}

fn element_attribute(element: &AXUIElement, name: &str) -> Option<CFRetained<AXUIElement>> {
    attribute(element, name)?.downcast::<AXUIElement>().ok()
}

fn string_attribute(element: &AXUIElement, name: &str) -> Option<String> {
    attribute(element, name)?
        .downcast::<CFString>()
        .ok()
        .map(|value| value.to_string())
}

fn is_settable(element: &AXUIElement, name: &str) -> bool {
    let name = CFString::from_str(name);
    let mut settable: u8 = 0;
    // SAFETY: `settable` is a valid out-pointer for the duration of the call.
    let error = unsafe { element.is_attribute_settable(&name, NonNull::from(&mut settable)) };
    error == AXError::Success && settable != 0
}

fn focused(system: &AXUIElement) -> Option<CFRetained<AXUIElement>> {
    element_attribute(system, "AXFocusedUIElement")
        .or_else(|| {
            let app = element_attribute(system, "AXFocusedApplication")?;
            element_attribute(&app, "AXFocusedUIElement")
        })
        .or_else(|| {
            let pid = NSWorkspace::sharedWorkspace()
                .frontmostApplication()?
                .processIdentifier();
            // SAFETY: creating an application element for any pid has no preconditions.
            let app = unsafe { AXUIElement::new_application(pid) };
            element_attribute(&app, "AXFocusedUIElement").or_else(|| {
                enable_manual_accessibility(&app);
                element_attribute(&app, "AXFocusedUIElement")
            })
        })
}

fn enable_manual_accessibility(app: &AXUIElement) {
    let name = CFString::from_str("AXManualAccessibility");
    // SAFETY: `app` is a live application element and the value is a static CFBoolean.
    unsafe { app.set_attribute_value(&name, CFBoolean::new(true)) };
}

fn app_name(element: &AXUIElement) -> Option<String> {
    let mut pid: i32 = 0;
    // SAFETY: `pid` is a valid out-pointer for the duration of the call.
    let owner = if unsafe { element.pid(NonNull::from(&mut pid)) } == AXError::Success {
        NSRunningApplication::runningApplicationWithProcessIdentifier(pid)
    } else {
        NSWorkspace::sharedWorkspace().frontmostApplication()
    };
    owner?.localizedName().map(|name| name.to_string())
}

pub struct MacFocusProbe {}

impl MacFocusProbe {
    pub fn new() -> Self {
        MacFocusProbe {}
    }
}

impl Default for MacFocusProbe {
    fn default() -> Self {
        Self::new()
    }
}

impl FocusProbe for MacFocusProbe {
    fn focused_element(&self) -> FocusedElement {
        // SAFETY: AXIsProcessTrusted takes no arguments and only reads the TCC state.
        if !unsafe { AXIsProcessTrusted() } {
            return FocusedElement::Unknown;
        }
        // SAFETY: creating the system-wide element has no preconditions.
        let system = unsafe { AXUIElement::new_system_wide() };
        let Some(element) = focused(&system) else {
            return FocusedElement::None;
        };
        let role = string_attribute(&element, "AXRole");
        let editable = is_settable(&element, "AXValue")
            || is_settable(&element, "AXSelectedTextRange")
            || role
                .as_deref()
                .is_some_and(|role| EDITABLE_ROLES.contains(&role))
            || attribute(&element, "AXInsertionPointLineNumber").is_some();
        FocusedElement::Element {
            app: app_name(&element),
            role,
            editable,
        }
    }

    fn secure_input_enabled(&self) -> bool {
        // SAFETY: IsSecureEventInputEnabled takes no arguments and only reads global input state.
        unsafe { IsSecureEventInputEnabled() != 0 }
    }
}
