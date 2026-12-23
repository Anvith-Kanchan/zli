#![cfg(unix)]
use nix::{
    fcntl::{FcntlArg, OFlag, fcntl},
    pty::{Winsize, openpty},
    sys::{
        signal::{Signal, kill},
        termios::{Termios, tcgetattr},
    },
    unistd::Pid,
};
use std::{
    fs::File,
    io::{self, Read, Write},
    process::{Child, Command, Stdio},
    thread::sleep,
    time::{Duration, Instant},
};

struct Terminal {
    master: File,
    slave: File,
    original: Termios,
    child: Child,
    output: Vec<u8>,
}
impl Drop for Terminal {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
impl Terminal {
    fn launch(command: &mut Command) -> Self {
        let pty = openpty(
            Some(&Winsize {
                ws_row: 28,
                ws_col: 80,
                ws_xpixel: 0,
                ws_ypixel: 0,
            }),
            None,
        )
        .unwrap();
        let master = File::from(pty.master);
        let slave = File::from(pty.slave);
        let original = tcgetattr(&slave).unwrap();
        fcntl(&master, FcntlArg::F_SETFL(OFlag::O_NONBLOCK)).unwrap();
        let child = command
            .env("TERM", "xterm")
            .env_remove("NO_COLOR")
            .stdin(Stdio::from(slave.try_clone().unwrap()))
            .stdout(Stdio::from(slave.try_clone().unwrap()))
            .stderr(Stdio::from(slave.try_clone().unwrap()))
            .spawn()
            .unwrap();
        Self {
            master,
            slave,
            original,
            child,
            output: Vec::new(),
        }
    }
    fn read(&mut self) {
        let mut buf = [0; 8192];
        match self.master.read(&mut buf) {
            Ok(n) => self.output.extend_from_slice(&buf[..n]),
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => sleep(Duration::from_millis(5)),
            Err(e) => panic!("{e}"),
        }
    }
    fn until(&mut self, needle: &str) {
        let deadline = Instant::now() + Duration::from_secs(8);
        while !self
            .output
            .windows(needle.len())
            .any(|s| s == needle.as_bytes())
        {
            assert!(
                Instant::now() < deadline,
                "missing {needle:?} in {:?}",
                String::from_utf8_lossy(&self.output)
            );
            self.read()
        }
        self.output.clear()
    }
    fn finish(&mut self) {
        let deadline = Instant::now() + Duration::from_secs(8);
        loop {
            self.read();
            if let Some(status) = self.child.try_wait().unwrap() {
                assert!(status.success());
                break;
            }
            assert!(Instant::now() < deadline, "child did not stop")
        }
        assert_eq!(tcgetattr(&self.slave).unwrap(), self.original);
    }
}
#[test]
fn clock_restores_tty() {
    let mut term = Terminal::launch(&mut Command::new(env!("CARGO_BIN_EXE_clock")));
    term.until("\x1b[41m");
    term.master.write_all(b"q").unwrap();
    term.until(zli::SHOW_CURSOR);
    term.finish();
}
#[test]
fn csi_navigation_resize_and_selection() {
    let mut term = Terminal::launch(&mut Command::new(env!("CARGO_BIN_EXE_csi")));
    term.until("line number 23");
    term.master.write_all(b"k").unwrap();
    term.until("line number 23");
    kill(Pid::from_raw(term.child.id() as i32), Signal::SIGWINCH).unwrap();
    term.until("line number 23");
    term.master.write_all(b"j ").unwrap();
    term.until("Selected line 3");
    term.master.write_all(b"xq").unwrap();
    term.until(zli::SHOW_CURSOR);
    term.finish()
}
#[test]
fn grep_interactive() {
    let mut term = Terminal::launch(Command::new(env!("CARGO_BIN_EXE_grep")).arg("^hello"));
    term.until("reading from stdin...");
    term.master.write_all(b"hello there\n\x04").unwrap();
    term.until("\x1b[35m1\x1b[0m:\x1b[31mhello\x1b[0m there");
    term.finish()
}
#[test]
fn pagers_and_fallback() {
    for (cmd, needle) in [
        ("cat -n", "1\t"),
        ("", "Cargo.toml:2:name"),
        ("missing-zli-pager", "Cargo.toml:2:name"),
        ("false", "running $PAGER"),
    ] {
        let mut term = Terminal::launch(
            Command::new(env!("CARGO_BIN_EXE_grep"))
                .args(["-p", "--color=never", "^name", "Cargo.toml"])
                .env("PAGER", cmd),
        );
        term.until(needle);
        term.finish()
    }
}
