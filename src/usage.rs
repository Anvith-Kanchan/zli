use crate::{BOLD, Color, UNDERLINE, program, want_color};
use regex::{Captures, Regex};
use std::sync::LazyLock;

pub const USAGE_TRIM: u8 = 1;
pub const USAGE_HEADERS: u8 = 2;
pub const USAGE_FLAGS: u8 = 4;
pub const USAGE_PROGRAM: u8 = 8;
pub const USAGE_ALL: u8 = 15;

pub struct Usage {
    pub program: String,
    pub colors: bool,
    pub header: Color,
    pub flag: Color,
}
impl Default for Usage {
    fn default() -> Self {
        Self {
            program: program(),
            colors: want_color(),
            header: BOLD,
            flag: UNDERLINE,
        }
    }
}
impl Usage {
    pub fn format(&self, opts: u8, text: &str) -> String {
        static HEADER: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"(?-u)^\w[\w -]+:$").unwrap());
        static FLAG: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"(?-u)\B-{1,2}[a-z0-9=-]+\b").unwrap());
        let mut s = if opts & USAGE_TRIM != 0 {
            format!("{}\n", text.trim())
        } else {
            text.to_owned()
        };
        if opts & USAGE_PROGRAM != 0 {
            s = s.replace("%(prog)", &self.program)
        }
        if self.colors && opts & USAGE_HEADERS != 0 {
            let mut blank = true;
            s = s
                .split('\n')
                .map(|line| {
                    let is_header = blank && HEADER.is_match(line);
                    blank = line.is_empty();
                    if is_header {
                        self.header.paint(line, true)
                    } else {
                        line.into()
                    }
                })
                .collect::<Vec<_>>()
                .join("\n");
        }
        if self.colors && opts & USAGE_FLAGS != 0 {
            s = FLAG
                .replace_all(&s, |cap: &Captures<'_>| self.flag.paint(&cap[0], true))
                .into_owned()
        }
        s
    }
}
pub fn usage(opts: u8, text: &str) -> String {
    Usage::default().format(opts, text)
}
