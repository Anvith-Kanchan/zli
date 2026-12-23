//! Navigate with j/k or the arrow keys and select with space or Enter.
use std::io::{self, Write};
use zli::*;
fn redraw(sel: i32) -> io::Result<()> {
    erase_screen()?;
    print!(
        "{}",
        colorize("q to exit; j/k to move, space/enter to select", BOLD)
    );
    for i in 2..24 {
        to(i, 1, format_args!("  line number {i}"))?
    }
    to(sel, 1, colorize("→", BOLD))?;
    io::stdout().flush()
}
fn dialog(sel: i32, (w, h): (u16, u16)) -> io::Result<()> {
    let (x, y) = (i32::from(w) / 2 - 11, i32::from(h) / 2 - 2);
    to(y, x, "┌────────────────────┐")?;
    to(y + 1, x, "│                    │")?;
    to(
        y + 2,
        x,
        format_args!("│  {BOLD}Selected line {sel:<2}{RESET}  │"),
    )?;
    to(y + 3, x, "│                    │")?;
    to(y + 4, x, "└────────────────────┘")?;
    io::stdout().flush()
}
fn main() -> io::Result<()> {
    let _raw = make_raw(true)?;
    let mut size = terminal_size(io::stdout())?;
    let mut sel = 2;
    let mut modal = false;
    redraw(sel)?;
    loop {
        let ev = event::read()?;
        if let Some(new) = terminal_size_change(&ev) {
            size = new;
            redraw(sel)?;
            if modal {
                dialog(sel, size)?
            }
            continue;
        }
        let Event::Key(key) = ev else { continue };
        if key.kind == event::KeyEventKind::Release {
            continue;
        }
        if modal {
            modal = false;
            redraw(sel)?;
            continue;
        }
        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => return Ok(()),
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => return Ok(()),
            KeyCode::Down | KeyCode::Char('j') => sel = (sel + 1).min(23),
            KeyCode::Up | KeyCode::Char('k') => sel = (sel - 1).max(2),
            KeyCode::Char(' ') | KeyCode::Enter => {
                dialog(sel, size)?;
                modal = true;
                continue;
            }
            KeyCode::Char('l') if key.modifiers.contains(KeyModifiers::CONTROL) => {}
            _ => continue,
        }
        redraw(sel)?
    }
}
