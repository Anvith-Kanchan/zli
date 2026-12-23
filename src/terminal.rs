//! Terminal state, keyboard and resize events, and ANSI cursor operations.
pub use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyModifiers};
use crossterm::terminal::{disable_raw_mode, enable_raw_mode, is_raw_mode_enabled};
#[cfg(unix)]
use std::os::fd::AsFd as TerminalHandle;
#[cfg(windows)]
use std::os::windows::io::AsHandle as TerminalHandle;
use std::{
    fmt,
    io::{self, IsTerminal, Write},
};

pub fn is_terminal(stream: &impl IsTerminal) -> bool {
    stream.is_terminal()
}
#[cfg(any(unix, windows))]
pub fn terminal_size(stream: impl TerminalHandle) -> io::Result<(u16, u16)> {
    terminal_size::terminal_size_of(stream)
        .map(|(w, h)| (w.0, h.0))
        .ok_or_else(|| io::Error::other("terminal dimensions unavailable"))
}
/// Extract a resize from the same event stream used for key input.
pub fn terminal_size_change(event: &Event) -> Option<(u16, u16)> {
    match event {
        Event::Resize(w, h) => Some((*w, *h)),
        _ => None,
    }
}

pub const ERASE: &str = "\x1b[K";
pub const ERASE_SCREEN: &str = "\x1b[0;0H\x1b[J";
pub const HIDE_CURSOR: &str = "\x1b[?25l";
pub const SHOW_CURSOR: &str = "\x1b[?25h";
pub fn erase() -> io::Result<()> {
    io::stdout().write_all(ERASE.as_bytes())
}
pub fn erase_screen() -> io::Result<()> {
    io::stdout().write_all(ERASE_SCREEN.as_bytes())
}
pub fn replacef(text: impl fmt::Display) -> io::Result<()> {
    write!(io::stdout(), "{ERASE}\r{text}")
}
pub fn to(row: i32, col: i32, text: impl fmt::Display) -> io::Result<()> {
    write!(io::stdout(), "\x1b[{};{}H{text}", row.max(1), col.max(1))
}
fn relative(out: &mut impl Write, delta: i32, negative: char, positive: char) -> io::Result<()> {
    if delta != 0 {
        write!(
            out,
            "\x1b[{}{}",
            delta.unsigned_abs(),
            if delta < 0 { negative } else { positive }
        )?
    }
    Ok(())
}
pub fn move_by(row: i32, col: i32, text: impl fmt::Display) -> io::Result<()> {
    let mut out = io::stdout().lock();
    relative(&mut out, row, 'A', 'B')?;
    relative(&mut out, col, 'D', 'C')?;
    write!(out, "{text}")
}
pub fn modify(lines: i32, chars: i32, text: impl fmt::Display) -> io::Result<()> {
    let mut out = io::stdout().lock();
    relative(&mut out, lines, 'M', 'L')?;
    relative(&mut out, chars, 'P', '@')?;
    write!(out, "{text}")
}
fn control(code: &str) -> io::Result<()> {
    let mut out = io::stdout().lock();
    out.write_all(code.as_bytes())?;
    out.flush()
}
#[must_use = "keep the guard alive while the cursor should be hidden"]
pub struct HiddenCursor(());
pub fn hide_cursor() -> io::Result<HiddenCursor> {
    control(HIDE_CURSOR)?;
    Ok(HiddenCursor(()))
}
impl Drop for HiddenCursor {
    fn drop(&mut self) {
        let _ = control(SHOW_CURSOR);
    }
}

#[must_use = "dropping the guard restores terminal state"]
pub struct RawMode {
    cursor: Option<HiddenCursor>,
    restore: bool,
}
pub fn make_raw(hide: bool) -> io::Result<RawMode> {
    let restore = !is_raw_mode_enabled()?;
    if restore {
        enable_raw_mode()?
    }
    let mut guard = RawMode {
        cursor: None,
        restore,
    };
    if hide {
        guard.cursor = Some(hide_cursor()?)
    }
    Ok(guard)
}
impl Drop for RawMode {
    fn drop(&mut self) {
        self.cursor.take();
        if self.restore {
            let _ = disable_raw_mode();
            let _ = control("\n");
        }
    }
}
pub fn ask_password(min_len: usize) -> io::Result<String> {
    confirm_password(min_len, io::stdout(), rpassword::read_password)
}
pub fn confirm_password(
    min_len: usize,
    mut out: impl Write,
    mut read: impl FnMut() -> io::Result<String>,
) -> io::Result<String> {
    loop {
        write!(out, "Enter password for new user (will not echo): ")?;
        out.flush()?;
        let first = read()?;
        if first.chars().count() < min_len {
            writeln!(out, "\nNeed at least {min_len} characters")?;
            continue;
        }
        write!(out, "\nConfirm: ")?;
        out.flush()?;
        let second = read()?;
        writeln!(out)?;
        if first == second {
            return Ok(first);
        }
        writeln!(out, "Passwords did not match; try again.")?;
    }
}
/// Rust implementation of the upstream terminal's line editing, completion
/// and history facilities. Use the editor directly to install a custom helper.
pub use rustyline as editor;

pub fn line_editor(bracketed_paste: bool) -> editor::Result<editor::DefaultEditor> {
    let config = editor::Config::builder()
        .max_history_size(100)?
        .auto_add_history(true)
        .bracketed_paste(bracketed_paste)
        .build();
    editor::DefaultEditor::with_config(config)
}
pub fn read_password(prompt: &str) -> io::Result<String> {
    rpassword::prompt_password(prompt)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn movements() {
        let mut out = vec![];
        for n in [-3, 0, 2] {
            relative(&mut out, n, 'D', 'C').unwrap()
        }
        assert_eq!(out, b"\x1b[3D\x1b[2C");
    }
}
