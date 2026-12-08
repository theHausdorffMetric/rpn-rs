use std::io::Write;
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

fn rpn(args: &[&str], stdin: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_rpn"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(stdin.as_bytes())
        .unwrap();
    let start = Instant::now();
    while child.try_wait().unwrap().is_none() {
        assert!(
            start.elapsed() < Duration::from_secs(10),
            "rpn did not stop at end of input"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    child.wait_with_output().unwrap()
}

fn stdout(o: &Output) -> &str {
    std::str::from_utf8(&o.stdout).unwrap()
}

fn stderr(o: &Output) -> &str {
    std::str::from_utf8(&o.stderr).unwrap()
}

#[test]
fn piped_input_stops_at_end() {
    let o = rpn(&[], "1 2 +\n");
    assert!(o.status.success());
    assert_eq!(stdout(&o), "3\n");
}

#[test]
fn empty_input() {
    let o = rpn(&[], "");
    assert!(o.status.success());
    assert_eq!(stdout(&o), "");
}

#[test]
fn piped_errors_go_to_stderr_and_fail() {
    let o = rpn(&[], "1 2\n1 0 /\n+\n");
    assert!(!o.status.success());
    assert_eq!(stdout(&o), "3\n");
    assert_eq!(stderr(&o), "rpn: line 2: /: division by zero\n");
}

#[test]
fn exit_ends_piped_input() {
    let o = rpn(&[], "1 2 + exit\n5\n");
    assert!(o.status.success());
    assert_eq!(stdout(&o), "3\n");
}

#[test]
fn one_shot_arguments() {
    let o = rpn(&["2", "3", "*", "1"], "");
    assert!(o.status.success());
    assert_eq!(stdout(&o), "6\n1\n");

    let o = rpn(&["5 3 -"], "");
    assert_eq!(stdout(&o), "2\n");

    let o = rpn(&["foo"], "");
    assert!(!o.status.success());
    assert_eq!(stderr(&o), "rpn: unknown word: foo\n");
}

#[test]
fn help_and_version() {
    let o = rpn(&["--help"], "");
    assert!(o.status.success());
    assert!(stdout(&o).contains("Usage: rpn"));
    assert!(stdout(&o).contains("rolld"));

    let o = rpn(&["--version"], "");
    assert_eq!(stdout(&o), format!("rpn {}\n", env!("CARGO_PKG_VERSION")));
}

#[test]
fn vars_lists_variables() {
    let o = rpn(&["3 =x 4 =y vars"], "");
    assert_eq!(stdout(&o), "x = 3\ny = 4\n");
    let o = rpn(&["vars"], "");
    assert_eq!(stdout(&o), "(no variables)\n");
}
