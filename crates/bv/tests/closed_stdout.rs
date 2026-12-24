//! `bvr --robot-insights | head` closes stdout before the payload is written.
//! That must end the process quietly, not with a `println!` panic.

use std::process::{Command, Stdio};

const REPO_ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");

#[test]
fn reader_closing_stdout_ends_bvr_without_a_panic() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_bvr"))
        .current_dir(REPO_ROOT)
        .args(["--robot-insights", "--db", ".beads/issues.jsonl"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("binary runs");
    drop(child.stdout.take());
    let out = child.wait_with_output().expect("bvr exits");
    let stderr = String::from_utf8_lossy(&out.stderr);

    assert!(!stderr.contains("panicked"), "bvr panicked:\n{stderr}");
    // Unix dies from SIGPIPE, which shells report as 141.
    let expected = if cfg!(windows) { Some(141) } else { None };
    assert_eq!(out.status.code(), expected, "stderr:\n{stderr}");
}
