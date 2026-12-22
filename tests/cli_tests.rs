//! Runs the `eval-cli` binary on stdin blocks.

use std::io::Write;
use std::process::{Command, Output, Stdio};

fn run(input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_eval-cli"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

#[test]
fn scalar_substitution_works() {
    let out = run("expr: a*x\nsubst: {a: 3}\nvar: 2\n");
    assert!(out.status.success());
    assert_eq!(String::from_utf8_lossy(&out.stdout), "a*x = 6\n");
}

#[test]
fn array_substitution_is_an_error_and_the_next_block_still_runs() {
    for array in ["[]", "[3, 4]"] {
        let out = run(&format!(
            "expr: a*x\nsubst: {{a: {array}}}\nvar: 2\n\nexpr: 1 + 1\n"
        ));
        assert!(out.status.success(), "{array}: {:?}", out.status);
        assert_eq!(
            String::from_utf8_lossy(&out.stderr),
            "error: subst parse failed: 'a' must be a number, not an array\n"
        );
        assert_eq!(String::from_utf8_lossy(&out.stdout), "1 + 1 = 2\n");
    }
}
