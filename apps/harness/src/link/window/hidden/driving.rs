use objc2::MainThreadMarker;
use objc2::msg_send;
use objc2_app_kit::{NSApplication, NSEvent, NSEventModifierFlags, NSEventType, NSView, NSWindow};
use objc2_foundation::{NSPoint, NSString};
use tauri::webview::PlatformWebview;

const KEYS: [(&str, u16); 11] = [
    (",", 43),
    ("a", 0),
    ("b", 11),
    ("c", 8),
    ("n", 45),
    ("q", 12),
    ("r", 15),
    ("v", 9),
    ("w", 13),
    ("x", 7),
    ("z", 6),
];

pub fn on_main(shown: &PlatformWebview, order: &str, rest: &str) {
    let Some(main) = MainThreadMarker::new() else {
        return;
    };
    // SAFETY: Tauri hands out the live WKWebView, a view, and its live NSWindow, on the main
    // thread and for the time of this call.
    let (view, window): (&NSView, &NSWindow) =
        unsafe { (&*shown.inner().cast(), &*shown.ns_window().cast()) };
    let app = NSApplication::sharedApplication(main);
    match order {
        "key" => press(view, window, &app, rest),
        "close" => window.performClose(None),
        "menu" => choose(&app, rest),
        "pid" => {
            // SAFETY: the method takes nothing and returns a pid_t.
            let pid: i32 = unsafe { msg_send![view, _webProcessIdentifier] };
            println!("pid {pid}");
        }
        "place" => {
            let frame = window.frame();
            let (at, size) = (frame.origin, frame.size);
            println!("place {} {} {} {}", at.x, at.y, size.width, size.height);
        }
        "least" => {
            let least = window.minSize();
            println!("least {} {}", least.width, least.height);
        }
        _ => println!(
            "state visible={} active={} policy={} key={}",
            window.isVisible(),
            app.isActive(),
            app.activationPolicy().0,
            app.keyWindow().is_some(),
        ),
    }
}

fn press(view: &NSView, window: &NSWindow, app: &NSApplication, keys: &str) {
    let (flags, letter) = match keys.strip_prefix("cmd+") {
        Some(letter) => (NSEventModifierFlags::Command, letter),
        None => (NSEventModifierFlags::empty(), keys),
    };
    let Some(&(letter, code)) = KEYS.iter().find(|(name, _)| *name == letter) else {
        println!("key unknown");
        return;
    };
    let text = NSString::from_str(letter);
    let event = NSEvent::keyEventWithType_location_modifierFlags_timestamp_windowNumber_context_characters_charactersIgnoringModifiers_isARepeat_keyCode(
        NSEventType::KeyDown,
        NSPoint::new(0.0, 0.0),
        flags,
        0.0,
        window.windowNumber(),
        None,
        &text,
        &text,
        false,
        code,
    );
    let Some(event) = event else {
        return;
    };
    window.makeFirstResponder(Some(view));
    let by_page = window.performKeyEquivalent(&event);
    let by_menu = !by_page
        && app
            .mainMenu()
            .is_some_and(|menu| menu.performKeyEquivalent(&event));
    if !by_page && !by_menu {
        window.sendEvent(&event);
    }
    println!("key page={by_page} menu={by_menu}");
}

fn choose(app: &NSApplication, title: &str) {
    let Some(menu) = app.mainMenu() else {
        return;
    };
    let title = NSString::from_str(title);
    for top in menu.itemArray() {
        if let Some(menu) = top.submenu() {
            let at = menu.indexOfItemWithTitle(&title);
            if at >= 0 {
                let does = menu.itemAtIndex(at).and_then(|item| item.action());
                println!(
                    "chose {}",
                    does.map_or("nothing".into(), |does| does.name().to_string_lossy())
                );
                menu.performActionForItemAtIndex(at);
                return;
            }
        }
    }
    println!("menu unknown");
}
