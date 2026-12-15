use super::{matches, same, validate, wanted};
use crate::env_vars::Var;

fn var(name: &str, value: &str) -> Var {
    Var {
        name: name.into(),
        value: value.into(),
    }
}

// TEST_POINT: the filter field matches names and values case-insensitively, and an empty filter shows all.
#[test]
fn filter_matches_name_or_value() {
    assert!(matches("", "JAVA_HOME", "C:\\Java"));
    assert!(matches("java", "JAVA_HOME", "C:\\Jdk"));
    assert!(matches("jdk", "HOME", "C:\\Jdk"));
    assert!(!matches("python", "JAVA_HOME", "C:\\Jdk"));
}

// TEST_POINT: a blank added row, or a new name with no value, is never written; an existing variable cleared to empty is.
#[test]
fn new_rows_without_value_are_dropped() {
    let original = vec![var("TEMP", "x")];
    let rows = vec![var("", ""), var("NEW", ""), var("temp", "")];
    assert_eq!(wanted(rows, &original), vec![var("temp", "")]);
}

// TEST_POINT: order does not make the editor dirty; Save writes only when the set of variables changed.
#[test]
fn same_ignores_order() {
    let a = vec![var("A", "1"), var("B", "2")];
    let b = vec![var("B", "2"), var("A", "1")];
    assert!(same(&a, &b));
    assert!(!same(&a, &[var("A", "1")]));
}

// TEST_POINT: names must be present, free of =, and unique regardless of case.
#[test]
fn validate_rejects_bad_names() {
    assert!(validate(&[var("A", "1")]).is_ok());
    assert!(validate(&[var("", "1")]).is_err());
    assert!(validate(&[var("A=B", "1")]).is_err());
    assert!(validate(&[var("Path", "1"), var("PATH", "2")]).is_err());
}
