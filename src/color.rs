//! Composable SGR attributes. The packed representation matches zli's 64-bit layout.
use std::{
    fmt,
    io::{self, IsTerminal, Write},
    ops::BitOr,
};

#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash)]
pub struct Color(pub u64);
pub const RESET: Color = Color(0);
pub const BOLD: Color = Color(1);
pub const DIM: Color = Color(2);
pub const ITALIC: Color = Color(4);
pub const UNDERLINE: Color = Color(8);
pub const UNDERCURL: Color = Color(16);
pub const OVERLINE: Color = Color(32);
pub const REVERSE: Color = Color(64);
pub const CONCEALED: Color = Color(128);
pub const STRIKE_OUT: Color = Color(256);
pub const COLOR_ERROR: Color = Color(512);
pub const COLOR_OFFSET_FG: u32 = 16;
pub const COLOR_OFFSET_BG: u32 = 40;
const BASIC: u64 = 1 << 10;
const INDEXED: u64 = 1 << 11;
const RGB: u64 = 1 << 12;
const MODES: u64 = BASIC | INDEXED | RGB;
const MASK: u64 = 0xffffff;
const fn basic(n: u64) -> Color {
    Color(BASIC | (n << COLOR_OFFSET_FG))
}
pub const BLACK: Color = basic(0);
pub const RED: Color = basic(1);
pub const GREEN: Color = basic(2);
pub const YELLOW: Color = basic(3);
pub const BLUE: Color = basic(4);
pub const MAGENTA: Color = basic(5);
pub const CYAN: Color = basic(6);
pub const WHITE: Color = basic(7);

pub fn want_color() -> bool {
    io::stdout().is_terminal()
        && std::env::var_os("NO_COLOR").is_none()
        && std::env::var("TERM").as_deref() != Ok("dumb")
}
pub const fn color256(n: u8) -> Color {
    Color(INDEXED | ((n as u64) << COLOR_OFFSET_FG))
}
pub const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color(RGB | ((r as u64) << 16) | ((g as u64) << 24) | ((b as u64) << 32))
}
pub fn color_hex(s: &str) -> Color {
    let s = s.strip_prefix('#').unwrap_or(s);
    if !s.bytes().all(|b| b.is_ascii_hexdigit()) {
        return COLOR_ERROR;
    }
    let Ok(v) = u32::from_str_radix(s, 16) else {
        return COLOR_ERROR;
    };
    match s.len() {
        3 => rgb(
            (v >> 8) as u8 * 17,
            ((v >> 4) & 15) as u8 * 17,
            (v & 15) as u8 * 17,
        ),
        6 => rgb((v >> 16) as u8, (v >> 8) as u8, v as u8),
        _ => COLOR_ERROR,
    }
}
impl BitOr for Color {
    type Output = Self;
    fn bitor(self, other: Self) -> Self {
        self.combine(other)
    }
}
impl Color {
    pub const fn combine(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
    pub const fn bg(self) -> Self {
        let modes = self.0 & MODES;
        if modes == 0 {
            return self;
        }
        let attrs = self.0 & 0x3ff;
        Self(attrs | (modes << 3) | (((self.0 >> COLOR_OFFSET_FG) & MASK) << COLOR_OFFSET_BG))
    }
    pub fn brighten(self, n: i32) -> Self {
        let (mode, off) = if self.0 & (MODES << 3) != 0 {
            ((self.0 >> 3) & MODES, COLOR_OFFSET_BG)
        } else {
            (self.0 & MODES, COLOR_OFFSET_FG)
        };
        if n == 0 || mode == 0 {
            return self;
        }
        let v = ((self.0 >> off) & MASK) as i32;
        let new = match mode {
            BASIC | INDEXED if v < 16 => {
                if n > 0 {
                    v | 8
                } else {
                    v & !8
                }
            }
            INDEXED if v >= 232 => v.saturating_add(n).clamp(232, 255),
            INDEXED => {
                let low = v - ((v - 16) % 36) / 6 * 6;
                v.saturating_add(n.saturating_mul(6)).clamp(low, low + 30)
            }
            RGB => {
                let [r, g, b] = [v & 255, (v >> 8) & 255, v >> 16];
                let shift = n.clamp(-r.min(g).min(b), 255 - r.max(g).max(b));
                (r + shift) | ((g + shift) << 8) | ((b + shift) << 16)
            }
            _ => return self,
        };
        Self((self.0 & !(MASK << off)) | ((new as u64) << off))
    }
    /// Render the escape sequence with explicit control over terminal detection.
    pub fn escape(self, enabled: bool) -> String {
        if !enabled || self.0 & COLOR_ERROR.0 != 0 {
            return String::new();
        }
        if self == RESET {
            return "\x1b[0m".into();
        }
        let mut out = String::with_capacity(24);
        self.push_escape(&mut out);
        out
    }

    // Append directly so paint can share a single allocation with its text.
    fn push_escape(self, out: &mut String) {
        use fmt::Write as _;
        out.push_str("\x1b[");
        let start = out.len();
        for (i, code) in ["1;", "2;", "3;", "4;", "4:3;", "53;", "7;", "8;", "9;"]
            .iter()
            .enumerate()
        {
            if self.0 & (1 << i) != 0 {
                out.push_str(code);
            }
        }
        for (shift, offset, base) in [(0, COLOR_OFFSET_FG, 30), (3, COLOR_OFFSET_BG, 40)] {
            let v = (self.0 >> offset) & MASK;
            match (self.0 >> shift) & MODES {
                BASIC => write!(out, "{};", base + v + if v >= 8 { 52 } else { 0 }),
                INDEXED => write!(out, "{};5;{v};", base + 8),
                RGB => write!(
                    out,
                    "{};2;{};{};{};",
                    base + 8,
                    v & 255,
                    (v >> 8) & 255,
                    v >> 16
                ),
                _ => continue,
            }
            .expect("writing to a String cannot fail");
        }
        if out.len() > start {
            out.pop(); // trailing separator
        }
        out.push('m');
    }
    pub fn paint(self, text: &str, enabled: bool) -> String {
        if !enabled || self == RESET {
            return text.into();
        }
        if self.0 & COLOR_ERROR.0 != 0 {
            return format!("(zli.Color ERROR invalid hex color){text}");
        }
        let mut out = String::with_capacity(text.len() + 28);
        self.push_escape(&mut out);
        out.push_str(text);
        out.push_str("\x1b[0m");
        out
    }
}
impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.escape(want_color()))
    }
}
pub fn colorize(text: &str, c: Color) -> String {
    c.paint(text, want_color())
}
pub fn colorf(text: impl fmt::Display, c: Color) -> io::Result<()> {
    write!(io::stdout(), "{}", colorize(&text.to_string(), c))
}
pub fn colorln(text: &str, c: Color) -> io::Result<()> {
    writeln!(io::stdout(), "{}", colorize(text, c))
}

/// Strip SGR codes only. Keep other terminal controls and incomplete sequences.
pub fn decolor(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = String::with_capacity(bytes.len());
    let mut start = 0;
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] != 0x1b {
            let Some(offset) = text[i..].find('\x1b') else {
                break;
            };
            i += offset;
        }
        let esc = i;
        i += 1;
        if bytes.get(i) != Some(&b'[') {
            continue;
        }
        i += 1;
        // ASCII digits, colon and semicolon form a contiguous range.
        while matches!(bytes.get(i), Some(b'0'..=b';')) {
            i += 1;
        }
        if bytes.get(i) == Some(&b'm') {
            // Both slice boundaries are next to ASCII, even in UTF-8 text.
            if start < esc {
                out.push_str(&text[start..esc]);
            }
            i += 1;
            start = i;
        }
    }
    if start < bytes.len() {
        out.push_str(&text[start..]);
    }
    out
}
