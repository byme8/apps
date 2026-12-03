use std::cell::RefCell;

use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObject};
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::{
    NSControlStateValueOff, NSControlStateValueOn, NSImage, NSMenu, NSMenuItem, NSStatusBar,
    NSStatusItem, NSStatusItemBehavior, NSVariableStatusItemLength,
};
use objc2_foundation::NSString;

use crate::platform::{TrayAction, TrayIcon, TrayItem, TrayMenuEntry, TraySink};

pub struct TargetIvars {
    sink: TraySink,
    actions: RefCell<Vec<TrayAction>>,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "NoBSWhisperTrayTarget"]
    #[ivars = TargetIvars]
    struct TrayTarget;

    impl TrayTarget {
        #[unsafe(method(chosen:))]
        fn chosen(&self, item: &NSMenuItem) {
            let action = usize::try_from(item.tag())
                .ok()
                .and_then(|index| self.ivars().actions.borrow().get(index).copied());
            if let Some(action) = action {
                (self.ivars().sink)(action);
            }
        }
    }
);

impl TrayTarget {
    fn new(mtm: MainThreadMarker, sink: TraySink) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(TargetIvars {
            sink,
            actions: RefCell::new(Vec::new()),
        });
        // SAFETY: NSObject's init on a freshly allocated instance with its ivars set.
        unsafe { msg_send![super(this), init] }
    }
}

pub struct MacTray {
    mtm: MainThreadMarker,
    item: Retained<NSStatusItem>,
    menu: Retained<NSMenu>,
    target: Retained<TrayTarget>,
}

impl MacTray {
    pub fn new(on_action: TraySink) -> Self {
        let mtm = MainThreadMarker::new().expect("the tray is created on the main thread");
        let item = NSStatusBar::systemStatusBar().statusItemWithLength(NSVariableStatusItemLength);
        item.setBehavior(NSStatusItemBehavior::TerminationOnRemoval);
        let menu = NSMenu::new(mtm);
        menu.setAutoenablesItems(false);
        item.setMenu(Some(&menu));
        let mut tray = MacTray {
            mtm,
            item,
            menu,
            target: TrayTarget::new(mtm, on_action),
        };
        tray.set_icon(TrayIcon::Idle, "NoBS Whisper");
        tray
    }

    fn menu_item(&self, title: &str, tag: Option<isize>) -> Retained<NSMenuItem> {
        let action = tag.map(|_| sel!(chosen:));
        // SAFETY: a fresh NSMenuItem initialised with a valid title, selector and empty key equivalent.
        let item = unsafe {
            NSMenuItem::initWithTitle_action_keyEquivalent(
                NSMenuItem::alloc(self.mtm),
                &NSString::from_str(title),
                action,
                &NSString::new(),
            )
        };
        if let Some(tag) = tag {
            item.setTag(tag);
            let target: &AnyObject = &self.target;
            // SAFETY: the target is retained by MacTray for as long as the menu exists.
            unsafe { item.setTarget(Some(target)) };
        }
        item
    }
}

fn symbol_name(icon: TrayIcon) -> &'static str {
    match icon {
        TrayIcon::Idle | TrayIcon::Paused => "waveform",
        TrayIcon::Recording => "waveform.circle.fill",
        TrayIcon::Busy => "waveform.circle",
        TrayIcon::Problem => "exclamationmark.triangle",
    }
}

impl TrayItem for MacTray {
    fn set_icon(&mut self, icon: TrayIcon, tooltip: &str) {
        let Some(button) = self.item.button(self.mtm) else {
            return;
        };
        let description = NSString::from_str("NoBS Whisper");
        let image = NSImage::imageWithSystemSymbolName_accessibilityDescription(
            &NSString::from_str(symbol_name(icon)),
            Some(&description),
        );
        if let Some(image) = &image {
            image.setTemplate(true);
        }
        button.setImage(image.as_deref());
        button.setAppearsDisabled(icon == TrayIcon::Paused);
        button.setToolTip(Some(&NSString::from_str(tooltip)));
    }

    fn set_menu(&mut self, entries: &[TrayMenuEntry]) {
        self.menu.removeAllItems();
        let mut actions = Vec::new();
        for entry in entries {
            let item = match entry {
                TrayMenuEntry::Separator => NSMenuItem::separatorItem(self.mtm),
                TrayMenuEntry::Label(text) => {
                    let item = self.menu_item(text, None);
                    item.setEnabled(false);
                    item
                }
                TrayMenuEntry::Action {
                    action,
                    label,
                    enabled,
                    checked,
                } => {
                    let item = self.menu_item(label, Some(actions.len() as isize));
                    actions.push(*action);
                    item.setEnabled(*enabled);
                    item.setState(if *checked {
                        NSControlStateValueOn
                    } else {
                        NSControlStateValueOff
                    });
                    item
                }
            };
            self.menu.addItem(&item);
        }
        *self.target.ivars().actions.borrow_mut() = actions;
    }
}

impl Drop for MacTray {
    fn drop(&mut self) {
        NSStatusBar::systemStatusBar().removeStatusItem(&self.item);
    }
}
