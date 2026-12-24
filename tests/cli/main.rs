use std::env::consts::{ARCH, OS};
use std::process::{Command, Output};

fn canary(arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_canary"))
        .args(arguments)
        .output()
        .expect("the binary was built for this test")
}

#[test]
fn reports_version_and_system() {
    let output = canary(&[]);
    assert!(output.status.success());
    let expected = format!("canary {} {OS} {ARCH}\n", env!("CARGO_PKG_VERSION"));
    assert_eq!(String::from_utf8_lossy(&output.stdout), expected);
}

#[test]
fn prints_version() {
    let output = canary(&["--version"]);
    assert!(output.status.success());
    let expected = format!("canary {}\n", env!("CARGO_PKG_VERSION"));
    assert_eq!(String::from_utf8_lossy(&output.stdout), expected);
}

#[test]
fn prints_help() {
    let output = canary(&["--help"]);
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("Usage: canary"));
}

#[test]
fn refuses_an_unknown_argument() {
    let output = canary(&["--nope"]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(output.stdout, [] as [u8; 0]);
    assert!(String::from_utf8_lossy(&output.stderr).contains("--nope"));
}
