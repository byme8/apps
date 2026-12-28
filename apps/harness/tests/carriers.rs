#![cfg(target_os = "macos")]

mod hidden;

use std::time::Duration;

use hidden::App;

const SOON: Duration = Duration::from_secs(5);
const LISTEN: &str = "window.said = [], addEventListener('keydown', ({ key, metaKey }) => said.push(metaKey + key), true), document.querySelector('[aria-label=Message]').focus()";

fn uploads(app: &mut App, body: &str) -> String {
    let headers = "{ headers: { 'x-thread': '1', 'x-number': '1' } }";
    app.eval(&format!(
        "(window.told = '', window.__TAURI_INTERNALS__.invoke('upload', {body}, {headers})
        .then(() => {{ told = 'taken' }}, (problem) => {{ told = problem }}))"
    ));
    app.until("told !== ''");
    app.eval("told")
}

#[test]
fn a_picture_of_20_mb_is_taken_as_bytes_and_never_as_json() {
    let mut app = App::start();
    assert_eq!(uploads(&mut app, "new ArrayBuffer(20000000)"), "taken");
    assert_eq!(uploads(&mut app, "new ArrayBuffer(0)"), "taken");
    let refused = "The web view did not hand over its bytes.";
    assert_eq!(uploads(&mut app, "{ bytes: [1, 2] }"), refused);
}

#[test]
fn cmd_c_and_cmd_x_with_nothing_selected_reach_the_page_before_the_menu() {
    let mut app = App::start();
    app.eval(LISTEN);
    for key in ["c", "x"] {
        app.order(&format!("key cmd+{key}"));
        let taken = app.hear("key", SOON);
        assert_eq!(taken.as_deref(), Some("page=true menu=false"));
        app.until(&format!("said.includes('true{key}')"));
    }
}
