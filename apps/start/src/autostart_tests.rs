use std::path::Path;

use super::{command_line, runs, turned_off};

#[test]
fn command_line_quotes_the_path() {
    let exe = Path::new(r"C:\Program Files\NoBS\start.exe");
    assert_eq!(command_line(exe), r#""C:\Program Files\NoBS\start.exe""#);
}

#[test]
fn registered_line_for_this_exe_counts_in_any_case() {
    let exe = Path::new(r"C:\Program Files\NoBS\start.exe");
    assert!(runs(&command_line(exe), exe));
    assert!(runs(r#""c:\program files\nobs\START.EXE""#, exe));
    assert!(runs(r"C:\Program Files\NoBS\start.exe", exe));
}

#[test]
fn registered_line_for_another_exe_does_not_count() {
    let exe = Path::new(r"C:\Program Files\NoBS\start.exe");
    assert!(!runs(r#""F:\my\nobs\Start\target\debug\start.exe""#, exe));
    assert!(!runs("", exe));
}

#[test]
fn task_manager_switch_is_off_on_an_odd_first_byte() {
    assert!(turned_off(&[3, 0, 0, 0]));
    assert!(turned_off(&[7, 0, 0, 0]));
    assert!(!turned_off(&[2, 0, 0, 0]));
    assert!(!turned_off(&[6, 0, 0, 0]));
    assert!(!turned_off(&[]));
}
