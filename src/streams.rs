//! Input, output, diagnostics and test doubles with no process-wide stream overrides.
use std::{
    env, fmt,
    fs::File,
    io::{self, Cursor, IsTerminal, Read, Write},
    path::Path,
    process::{self, Command, Stdio},
};

pub const STDIN_MESSAGE: &str = "reading from stdin...";
pub fn program() -> String {
    env::args_os()
        .next()
        .and_then(|s| {
            Path::new(&s)
                .file_name()
                .map(|s| s.to_string_lossy().into_owned())
        })
        .unwrap_or_default()
}
pub fn diagnostic(mut out: impl Write, name: &str, message: impl fmt::Display) -> io::Result<()> {
    if !name.is_empty() {
        write!(out, "{name}: ")?
    }
    writeln!(out, "{message}")
}
pub fn errorf(message: impl fmt::Display) {
    let _ = diagnostic(io::stderr().lock(), &program(), message);
}
pub fn fatalf(message: impl fmt::Display) -> ! {
    fatal_with(1, message)
}
pub fn fatal_with(code: i32, message: impl fmt::Display) -> ! {
    errorf(message);
    process::exit(code)
}
pub fn f<T, E: fmt::Display>(result: Result<T, E>) -> T {
    result.unwrap_or_else(|err| fatalf(err))
}

/// Streams and terminal capabilities of a single invocation.
pub struct Cli<R, W, E> {
    pub stdin: R,
    pub stdout: W,
    pub stderr: E,
    pub program: String,
    pub stdin_message: String,
    pub interactive_in: bool,
    pub interactive_out: bool,
    pub exit_code: u8,
}
pub type TestCli = Cli<Cursor<Vec<u8>>, Vec<u8>, Vec<u8>>;
pub fn test(program: impl Into<String>, input: impl Into<Vec<u8>>) -> TestCli {
    Cli::new(program, Cursor::new(input.into()), vec![], vec![])
}
pub fn stdio() -> Cli<io::Stdin, io::Stdout, io::Stderr> {
    let mut cli = Cli::new(program(), io::stdin(), io::stdout(), io::stderr());
    cli.interactive_in = cli.stdin.is_terminal();
    cli.interactive_out = cli.stdout.is_terminal();
    cli
}
impl<R: Read, W: Write, E: Write> Cli<R, W, E> {
    pub fn new(program: impl Into<String>, stdin: R, stdout: W, stderr: E) -> Self {
        Self {
            stdin,
            stdout,
            stderr,
            program: program.into(),
            stdin_message: STDIN_MESSAGE.into(),
            interactive_in: false,
            interactive_out: false,
            exit_code: 1,
        }
    }
    pub fn errorf(&mut self, message: impl fmt::Display) -> io::Result<()> {
        diagnostic(&mut self.stderr, &self.program, message)
    }
    /// Use with the question mark operator to unwind normally and run destructors.
    pub fn fatal<T>(&mut self, message: impl fmt::Display) -> Result<T, u8> {
        let _ = self.errorf(message);
        Err(self.exit_code)
    }
    fn notify(&mut self, quiet: bool, suffix: &str) -> io::Result<()> {
        if !quiet && self.interactive_in {
            write!(
                self.stderr,
                "{}: {}{suffix}",
                self.program, self.stdin_message
            )?;
            self.stderr.flush()?
        }
        Ok(())
    }
    pub fn input_or_file(&mut self, path: &str, quiet: bool) -> io::Result<Box<dyn Read + '_>> {
        if matches!(path, "" | "-") {
            self.notify(quiet, "\r")?;
            Ok(Box::new(&mut self.stdin))
        } else {
            Ok(Box::new(File::open(path)?))
        }
    }
    pub fn output_or_file(
        &mut self,
        path: &str,
        create: impl FnOnce(&str) -> io::Result<File>,
    ) -> io::Result<Box<dyn Write + '_>> {
        if matches!(path, "" | "-") {
            Ok(Box::new(&mut self.stdout))
        } else {
            Ok(Box::new(create(path)?))
        }
    }
    pub fn input_or_args(
        &mut self,
        args: Vec<String>,
        sep: &str,
        quiet: bool,
    ) -> io::Result<Vec<String>> {
        if !args.is_empty() {
            return Ok(args);
        }
        self.notify(quiet, "")?;
        let mut s = String::new();
        self.stdin.read_to_string(&mut s)?;
        if self.interactive_in && !quiet {
            write!(self.stderr, "\r")?;
            self.stderr.flush()?
        }
        Ok(s.strip_suffix('\n')
            .unwrap_or(&s)
            .split(|c: char| sep.contains(c))
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .collect())
    }
}
pub fn input_or_file(path: &str, quiet: bool) -> io::Result<Box<dyn Read>> {
    if matches!(path, "" | "-") {
        stdio().notify(quiet, "\r")?;
        Ok(Box::new(io::stdin()))
    } else {
        Ok(Box::new(File::open(path)?))
    }
}
pub fn output_or_file(
    path: &str,
    create: impl FnOnce(&str) -> io::Result<File>,
) -> io::Result<Box<dyn Write>> {
    if matches!(path, "" | "-") {
        Ok(Box::new(io::stdout()))
    } else {
        Ok(Box::new(create(path)?))
    }
}
pub fn input_or_args(args: Vec<String>, sep: &str, quiet: bool) -> io::Result<Vec<String>> {
    stdio().input_or_args(args, sep, quiet)
}

/// Run a pager directly, without invoking a shell. A pager which fails to
/// start leaves the input untouched, so it can still be copied to stdout.
pub fn pager(mut text: impl Read) -> io::Result<()> {
    let command = env::var("PAGER").unwrap_or_default();
    let mut words = command.split_whitespace();
    let Some(exe) = words.next().filter(|_| io::stdout().is_terminal()) else {
        return io::copy(&mut text, &mut io::stdout().lock()).map(|_| ());
    };
    let mut child = match Command::new(exe).args(words).stdin(Stdio::piped()).spawn() {
        Err(e) => {
            errorf(format_args!("zli.Pager: running $PAGER: {e}"));
            return io::copy(&mut text, &mut io::stdout().lock()).map(|_| ());
        }
        Ok(child) => child,
    };
    let copied = io::copy(&mut text, &mut child.stdin.take().expect("piped stdin"));
    let status = child.wait()?;
    if !status.success() {
        errorf(format_args!("zli.Pager: running $PAGER: {status}"))
    }
    match copied {
        Err(err) if err.kind() != io::ErrorKind::BrokenPipe => Err(err),
        _ => Ok(()),
    }
}
pub fn pager_stdout<T>(render: impl FnOnce(&mut Vec<u8>) -> io::Result<T>) -> io::Result<T> {
    let mut buf = Vec::new();
    let result = render(&mut buf)?;
    pager(&buf[..])?;
    Ok(result)
}

/// Intercept only this test instance's exits. Other panics keep unwinding.
#[derive(Default)]
pub struct TestExit(std::sync::Arc<()>);
struct ExitSignal(std::sync::Arc<()>, i32);
impl TestExit {
    pub fn exit(&self, code: i32) -> ! {
        std::panic::resume_unwind(Box::new(ExitSignal(self.0.clone(), code)))
    }
    pub fn catch<T>(&self, run: impl FnOnce() -> T + std::panic::UnwindSafe) -> Result<T, i32> {
        match std::panic::catch_unwind(run) {
            Ok(value) => Ok(value),
            Err(e) => {
                if let Some(signal) = e.downcast_ref::<ExitSignal>()
                    && std::sync::Arc::ptr_eq(&signal.0, &self.0)
                {
                    return Err(signal.1);
                }
                std::panic::resume_unwind(e)
            }
        }
    }
}
