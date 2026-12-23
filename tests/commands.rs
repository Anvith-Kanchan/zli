use std::{
    io::Write,
    process::{Command, Output, Stdio},
};
fn grep(args: &[&str], input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_grep"))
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
        .write_all(input.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}
#[test]
fn grep_stdin() {
    for (args, want, code) in [
        (vec!["^package"], "2:package main\n", 0),
        (vec!["package", "-o"], "2:package\n", 0),
        (vec!["-quiet", "package"], "", 0),
        (vec!["-q", "missing"], "", 1),
        (vec!["-p", "package"], "2:package main\n", 0),
        (
            vec!["--colour=always", "package"],
            "\x1b[35m2\x1b[0m:\x1b[31mpackage\x1b[0m main\n",
            0,
        ),
        (vec!["--", "-x"], "3:-x\n", 0),
    ] {
        let result = grep(&args, "hello\npackage main\r\n-x\n");
        assert_eq!(result.status.code(), Some(code), "{args:?}");
        assert_eq!(result.stdout, want.as_bytes());
        assert!(result.stderr.is_empty());
    }
}
#[test]
fn grep_multiple_matches() {
    let result = grep(&["-o", "[0-9]+"], "a 12 b 34\n5\n");
    assert_eq!(result.stdout, b"1:12\n1:34\n2:5\n");
}
#[test]
fn grep_files() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("example.txt");
    std::fs::write(&p, "a\ncafé\n").unwrap();
    let path = p.to_str().unwrap();
    let result = grep(&["café", path, path], "");
    assert_eq!(
        result.stdout,
        format!("{path}:2:café\n{path}:2:café\n").as_bytes()
    );
    assert!(result.status.success());
}
#[test]
fn grep_errors_and_help() {
    for args in [
        vec![],
        vec!["("],
        vec!["--colour=xyz", "foo"],
        vec!["-bad"],
        vec!["x", "no-such-file-zli-test"],
    ] {
        let result = grep(&args, "");
        assert_eq!(result.status.code(), Some(2));
        assert!(!result.stderr.is_empty());
        assert!(result.stdout.is_empty());
    }
    let help = grep(&["-h"], "");
    assert!(help.status.success());
    assert!(help.stdout.starts_with(b"Usage: grep"));
}
#[test]
fn colortest_modes() {
    for (args, expected) in [
        (vec![], "38;5;255"),
        (vec!["bg"], "48;5;255"),
        (vec!["brighten", "26"], "Darken:"),
        (vec!["#123"], "38;2;17;34;51"),
    ] {
        let result = Command::new(env!("CARGO_BIN_EXE_colortest"))
            .args(args)
            .output()
            .unwrap();
        assert!(result.status.success());
        assert!(String::from_utf8_lossy(&result.stdout).contains(expected));
    }
}
#[cfg(feature = "profiling")]
#[test]
fn heap_recording() {
    let dir = tempfile::tempdir().unwrap();
    let heap = dir.path().join("heap.json");
    let result = grep(
        &["--memprofile", heap.to_str().unwrap(), "hello"],
        "hello\n",
    );
    assert!(result.status.success(), "{:?}", result.stderr);
    assert!(std::fs::read_to_string(heap).unwrap().contains("\"pps\""));
}
#[cfg(all(feature = "profiling", unix))]
#[test]
fn cpu_recording() {
    use pprof::protos::{Message, Profile};
    let dir = tempfile::tempdir().unwrap();
    let cpu = dir.path().join("cpu.pb");
    let result = grep(
        &["--cpu-profile", cpu.to_str().unwrap(), "hello"],
        "hello\n",
    );
    assert!(result.status.success(), "{:?}", result.stderr);
    let bytes = std::fs::read(cpu).unwrap();
    assert!(!bytes.is_empty());
    Profile::decode(&bytes[..]).unwrap();
}

#[test]
fn grep_reuses_lines_without_losing_cr_or_matches() {
    let result = grep(&["--color=never", "^"], "one\r\n\né\r");
    assert_eq!(result.stdout, "1:one\n2:\n3:é\r\n".as_bytes());
    let result = grep(&["--color=always", "-o", "xy"], "a\nxy é xy\n");
    let hit = "\x1b[35m2\x1b[0m:\x1b[31mxy\x1b[0m\n";
    assert_eq!(result.stdout, hit.repeat(2).as_bytes());
}
