use serde_json::{Value, json};

use crate::limits::{Limits, LimitsProblem, WindowKind};
use crate::server::command::Command;
use crate::server::event::Event;
use crate::server::wire::{WireError, answered};

fn outcome(answer: Result<Value, WireError>) -> Result<Limits, LimitsProblem> {
    let harness = "fake".to_string();
    match answered(Command::Limits { harness }, answer) {
        Some(Event::Limits { harness, outcome }) => {
            assert_eq!(harness, "fake");
            outcome
        }
        other => panic!("{other:?}"),
    }
}

fn refused(code: &str) -> Result<Limits, LimitsProblem> {
    let error = json!({ "code": code, "message": "no" });
    outcome(Err(serde_json::from_value(error).expect("an error")))
}

#[test]
fn the_limits_of_an_agent_are_read_from_the_answer() {
    let window = json!({ "id": "w", "kind": "weekly", "label": "Weekly", "used": 60 });
    let limits = json!({ "kind": "windows", "windows": [window] });
    let Ok(Limits::Windows { plan, windows }) = outcome(Ok(json!({ "limits": limits }))) else {
        panic!("no windows");
    };
    assert_eq!((plan, windows.len()), (None, 1));
    assert_eq!((windows[0].kind, windows[0].used), (WindowKind::Weekly, 60));

    let none = json!({ "limits": { "kind": "none" } });
    assert_eq!(outcome(Ok(none)), Ok(Limits::None));
}

#[test]
fn a_missing_sign_in_differs_from_every_other_failure() {
    assert_eq!(refused("signIn"), Err(LimitsProblem::SignIn));
    assert_eq!(refused("timeOut"), Err(LimitsProblem::Failed));
    let unknown = json!({ "limits": { "kind": "new" } });
    assert_eq!(outcome(Ok(unknown)), Err(LimitsProblem::Failed));
}
