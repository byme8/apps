use std::path::Path;

use block2::RcBlock;
use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_foundation::{NSError, NSString, NSURL, ns_string};
use objc2_web_kit::{WKContentRuleList, WKContentRuleListStore, WKWebView};

use super::ahead;
use crate::link::window::kept::AreKept;

const RULES: &str = r#"[{
    "trigger": { "url-filter": "^https?://", "resource-type": ["ping"] },
    "action": { "type": "block" }
}]"#;

pub fn keep(view: Retained<WKWebView>, folder: &Path, are_kept: AreKept) {
    let main = MainThreadMarker::new();
    if !main.is_some_and(|main| ahead::close_ways_past_the_policy(&view, main)) {
        eprintln!("pages are not shown, as WebKit does not close the ways past their policy");
        are_kept.set(false);
        return;
    }
    let store = main
        .zip(NSURL::from_directory_path(folder))
        // SAFETY: the address is a folder of ours, given to the main thread.
        .and_then(|(main, folder)| unsafe {
            WKContentRuleListStore::storeWithURL(Some(&folder), main)
        });
    let Some(store) = store else {
        are_kept.set(false);
        return;
    };
    let made = RcBlock::new(
        move |rules: *mut WKContentRuleList, problem: *mut NSError| {
            // SAFETY: WebKit calls this once on the main thread, with a live list or a live error.
            let (rules, problem) = unsafe { (rules.as_ref(), problem.as_ref()) };
            if let Some(rules) = rules {
                // SAFETY: `view` is a live web view, and this is the main thread.
                unsafe {
                    view.configuration()
                        .userContentController()
                        .addContentRuleList(rules);
                }
            } else {
                let why = problem.map(|problem| problem.localizedDescription().to_string());
                eprintln!("pages are not shown, as WebKit refused the rules for them: {why:?}");
            }
            are_kept.set(rules.is_some());
        },
    );
    // SAFETY: name and rules are given, and the block lives until WebKit has called it.
    unsafe {
        store.compileContentRuleListForIdentifier_encodedContentRuleList_completionHandler(
            Some(ns_string!("pages")),
            Some(&NSString::from_str(RULES)),
            Some(&made),
        );
    }
}
