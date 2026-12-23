//! A centered, resizable 24-hour clock.
use chrono::Local;
use std::{
    io::{self, Write},
    time::Duration,
};
use zli::*;

// Each nibble is a row of a four-by-five glyph.
const FONT: [[u8; 5]; 11] = [
    [15, 9, 9, 9, 15],
    [6, 2, 2, 2, 7],
    [15, 1, 6, 8, 15],
    [15, 1, 15, 1, 15],
    [3, 5, 9, 15, 1],
    [15, 8, 15, 1, 15],
    [15, 8, 15, 9, 15],
    [15, 1, 2, 4, 8],
    [15, 9, 15, 9, 15],
    [15, 9, 15, 1, 15],
    [0, 6, 0, 6, 0],
];
fn draw((w, h): (u16, u16)) -> io::Result<()> {
    let time = Local::now().format("%H:%M:%S").to_string();
    let cell = if want_color() {
        RED.bg().paint(" ", true)
    } else {
        "█".into()
    };
    erase_screen()?;
    if w < 46 || h < 5 {
        to(1, 1, time)?;
    } else {
        for (i, ch) in time.chars().enumerate() {
            let glyph = ch.to_digit(10).unwrap_or(10) as usize;
            for (j, row) in FONT[glyph].iter().enumerate() {
                let line: String = (0..4)
                    .rev()
                    .map(|bit| {
                        if row & (1 << bit) != 0 {
                            cell.as_str()
                        } else {
                            " "
                        }
                    })
                    .collect();
                to(
                    i32::from(h) / 2 - 1 + j as i32,
                    i32::from(w) / 2 - 22 + 6 * i as i32,
                    line,
                )?;
            }
        }
    }
    io::stdout().flush()
}
fn main() -> io::Result<()> {
    let _raw = make_raw(true)?;
    let mut size = terminal_size(io::stdout())?;
    loop {
        draw(size)?;
        let next = 1000 - Local::now().timestamp_subsec_millis();
        if event::poll(Duration::from_millis(next.into()))? {
            let ev = event::read()?;
            if let Some(new) = terminal_size_change(&ev) {
                size = new
            }
            if let Event::Key(k) = ev
                && (matches!(k.code, KeyCode::Esc | KeyCode::Char('q'))
                    || (k.code == KeyCode::Char('c')
                        && k.modifiers.contains(KeyModifiers::CONTROL)))
            {
                return Ok(());
            }
        }
    }
}
