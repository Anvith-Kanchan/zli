//! A small grep demonstrating zli's parser, terminal-aware output and pager.
use regex::Regex;
use std::{
    io::{self, BufRead, BufReader, IsTerminal, Write},
    process::ExitCode,
};
use zli::*;

const HELP: &str = r#"
Usage: grep [options..] pattern [file..]

Search files for a regular expression. With no files, read stdin.

Options:
    -h, -help                  Show this help.
    -o, -only-matching         Print each match separately.
    -q, -quiet, -silent        Stop at the first match without output.
    -color=when, -colour=when  Use auto, never, or always.
    -p, -pager                 Send output through $PAGER.

Exit code:
    0 for a match, 1 for no matches, 2 for an error.
"#;

struct Search {
    pattern: Regex,
    only: bool,
    quiet: bool,
    color: bool,
    headers: bool,
}
impl Search {
    fn scan(&self, files: &[String], out: &mut dyn Write) -> io::Result<u8> {
        let mut status = 1;
        let number = MAGENTA.escape(self.color);
        let highlight = RED.escape(self.color);
        let reset = RESET.escape(self.color);
        let mut buf = String::new();
        for path in files {
            let input = input_or_file(path, false)
                .map_err(|e| io::Error::new(e.kind(), format!("{path}: {e}")))?;
            let mut reader = BufReader::new(input);
            let named = !matches!(path.as_str(), "-" | "");
            let mut show_header = named && self.headers;
            let prefix = if named && !self.headers {
                format!("{path}:")
            } else {
                String::new()
            };
            let mut n = 0_u64;
            loop {
                buf.clear();
                if reader.read_line(&mut buf)? == 0 {
                    break;
                }
                n += 1;
                // Match BufRead::lines, including a literal CR at EOF.
                let line = match buf.strip_suffix('\n') {
                    Some(s) => s.strip_suffix('\r').unwrap_or(s),
                    None => buf.as_str(),
                };
                let mut matches = self.pattern.find_iter(line).peekable();
                let matched = if self.only || self.color {
                    matches.peek().is_some()
                } else {
                    self.pattern.is_match(line)
                };
                if !matched {
                    continue;
                }
                if self.quiet {
                    return Ok(0);
                }
                status = 0;
                if show_header {
                    writeln!(out, "{}", (BOLD | UNDERLINE).paint(path, self.color))?;
                    show_header = false;
                }
                if self.only {
                    for m in matches {
                        writeln!(
                            out,
                            "{prefix}{number}{n}{reset}:{highlight}{}{reset}",
                            m.as_str()
                        )?;
                    }
                } else if self.color {
                    write!(out, "{prefix}{number}{n}{reset}:")?;
                    let mut last = 0;
                    for m in matches {
                        write!(
                            out,
                            "{}{highlight}{}{reset}",
                            &line[last..m.start()],
                            m.as_str()
                        )?;
                        last = m.end();
                    }
                    writeln!(out, "{}", &line[last..])?;
                } else {
                    writeln!(out, "{prefix}{n}:{line}")?;
                }
            }
        }
        Ok(status)
    }
}
fn run() -> Result<u8, Box<dyn std::error::Error>> {
    let mut flags = Flags::new(std::env::args());
    let help = flags.bool(false, &["h", "help"]);
    let only = flags.bool(false, &["o", "only-matching"]);
    let quiet = flags.bool(false, &["q", "quiet", "silent"]);
    let page = flags.bool(false, &["p", "pager"]);
    let color = flags.string("auto", &["color", "colour"]);
    flags.parse()?;
    let _profile = flags.profile()?;
    if help.get() {
        print!("{}", usage(USAGE_ALL, HELP));
        return Ok(0);
    }
    let color = match color.get().as_str() {
        "auto" => want_color(),
        "always" => true,
        "never" => false,
        v => return Err(format!("invalid value for -color: {v:?}").into()),
    };
    let pattern = flags
        .shift()
        .filter(|s| !s.is_empty())
        .ok_or("need a pattern")?;
    let search = Search {
        pattern: Regex::new(&pattern)?,
        only: only.get(),
        quiet: quiet.get(),
        color,
        headers: !page.get() && io::stdout().is_terminal(),
    };
    if flags.args.is_empty() {
        flags.args.push("-".into())
    }
    if page.get() {
        Ok(pager_stdout(|buf| search.scan(&flags.args, buf))?)
    } else {
        let mut out = io::BufWriter::new(io::stdout().lock());
        let result = search.scan(&flags.args, &mut out)?;
        out.flush()?;
        Ok(result)
    }
}
fn main() -> ExitCode {
    match run() {
        Ok(status) => status.into(),
        Err(e) => {
            errorf(e);
            2.into()
        }
    }
}
