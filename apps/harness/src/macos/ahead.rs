use objc2::rc::Retained;
use objc2::runtime::{AnyObject, Bool, NSObjectProtocol};
use objc2::{ClassType, MainThreadMarker, msg_send, sel};
use objc2_foundation::{NSArray, NSString};
use objc2_web_kit::{WKPreferences, WKWebView};

const PAST_EVERY_POLICY: [&str; 2] = ["LinkPreconnect", "PeerConnectionEnabled"];

pub fn close_ways_past_the_policy(view: &WKWebView, _: MainThreadMarker) -> bool {
    // SAFETY: `view` is live, and this is the main thread.
    let preferences = unsafe { view.configuration().preferences() };
    let has_list = WKPreferences::class()
        .metaclass()
        .responds_to(sel!(_features));
    if !has_list || !preferences.respondsToSelector(sel!(_setEnabled:forFeature:)) {
        return false;
    }
    // SAFETY: the class answers to `_features`, which takes nothing and returns an array of
    // features, each with a `key`; the setter and the getter take one of them.
    unsafe {
        let features: Retained<NSArray<AnyObject>> = msg_send![WKPreferences::class(), _features];
        PAST_EVERY_POLICY.iter().all(|name| {
            let own = features.iter().find(|feature| {
                let key: Retained<NSString> = msg_send![&**feature, key];
                key.to_string() == *name
            });
            let Some(own) = own else {
                return false;
            };
            let () = msg_send![&*preferences, _setEnabled: Bool::NO, forFeature: &*own];
            let is_on: Bool = msg_send![&*preferences, _isEnabledForFeature: &*own];
            !is_on.as_bool()
        })
    }
}
