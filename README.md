# zli for Rust

Build command-line tools with typed flags, terminal colors, interactive controls
and testable I/O. This is a Rust port of [Martin Tournoij's zli](https://github.com/arp242/zli)
based on [2d12e8b](https://github.com/arp242/zli/commit/2d12e8b7b832154c8170aab24655bcfb7bcb165f).
It builds with Cargo and requires no Go toolchain.

## Run the examples

Use the latest stable Rust toolchain.

```sh
git clone https://github.com/Anvith-Kanchan/zli.git
cd zli
cargo build --locked
cargo run --bin grep -- -o "cargo" README.md
cargo run --bin colortest -- brighten 26
cargo run --bin csi
cargo run --bin clock
```

| Command | What to try |
| --- | --- |
| [grep](https://github.com/Anvith-Kanchan/zli/blob/main/src/bin/grep.rs) | Pass a regex and files or pipe in text. Try `-h`, `-o`, `-q`, `-p` or `--color=always`. Exit codes are 0 for matches, 1 for no matches and 2 for errors. |
| [colortest](https://github.com/Anvith-Kanchan/zli/blob/main/src/bin/colortest.rs) | Run without arguments for the palette, use `bg` for backgrounds or quote a hex color such as `'#69f'`. |
| [csi](https://github.com/Anvith-Kanchan/zli/blob/main/src/bin/csi.rs) | In a terminal, use the arrows or j/k to navigate. Press Enter to select, any key to dismiss and q to quit. |
| [clock](https://github.com/Anvith-Kanchan/zli/blob/main/src/bin/clock.rs) | Resize the terminal while the clock runs. Press q or Esc to quit. |

## Use the library

Add the Git dependency to your application's Cargo.toml.

```toml
[dependencies]
zli = { git = "https://github.com/Anvith-Kanchan/zli.git" }
```

### Flags

Pass the full argument vector, including the program name. Use
`Flags::new(std::env::args())` in an application.

```rust
use zli::{Flags, ParseOptions, Source};

let mut args = Flags::new(["demo", "report", "-vv", "--format=csv", "-efoo", "-e", "bar"]);
let verbose = args.int_counter(0, &["v", "verbose"]);
let format = args.string("text", &["f", "format"]);
let exclude = args.string_list(vec![], &["e", "exclude"]);
args.parse_with(ParseOptions::positional(1, 1))?;

assert_eq!(verbose.get(), 2);
assert_eq!(format.get(), "csv");
assert_eq!(format.source(), Source::CommandLine);
assert_eq!(exclude.get(), ["foo", "bar"]);
assert_eq!(args.args, ["report"]);
# Ok::<(), zli::FlagError>(())
```

See the [flag guide](https://github.com/Anvith-Kanchan/zli/blob/main/flag.md) for environment defaults, aliases, optional
arguments, subcommands and multiple parsing passes.

### Color and help text

```rust
use zli::{BOLD, RED, color256, color_hex, decolor, usage, USAGE_ALL};

let style = BOLD | RED | color256(17).bg();
let painted = style.paint("warning", true);
assert_eq!(decolor(&painted), "warning");
assert_eq!(color_hex("#39f").paint("sky", false), "sky");
let help = usage(USAGE_ALL, "  %(prog) [file]\n\nOptions:\n  -v  Show details  ");
assert!(help.ends_with('\n'));
```

`colorize`, `colorf`, `colorln` and the Display implementation respect
`NO_COLOR`, `TERM=dumb` and redirected stdout. Use `paint(text, enabled)`
or `escape(enabled)` for explicit control. The palette demo always shows
escape sequences. Use `brighten(n)` with a negative number to darken.

### Streams and exit codes

`input_or_file` and `output_or_file` treat an empty path or `-` as a standard
stream. The output helper accepts a file creation policy such as
`|path| std::fs::File::create_new(path)`. The pager uses a whitespace-separated
`PAGER` command with no shell expansion and falls back to stdout on launch failure.

```rust
use std::io::Write;

let mut cli = zli::test("demo", "alpha\nbeta\n");
let words = cli.input_or_args(vec![], "\n", true)?;
writeln!(cli.stdout, "{} words", words.len())?;
assert_eq!(cli.stdout, b"2 words\n");
cli.exit_code = 2;
let status: Result<(), u8> = cli.fatal("missing file");
assert_eq!(status, Err(2));
assert_eq!(cli.stderr, b"demo: missing file\n");
# Ok::<(), std::io::Error>(())
```

Use `stdio()` for real streams. Returning a result from a command lets Rust
restore terminal state and finish profiles. The standalone `fatalf`, `fatal_with`
and `f` helpers exit immediately on failure. `TestExit::catch` isolates simulated
exits in tests that use an injected exit callback.

### Terminal and build information

Keep the guard from `make_raw(true)?` in scope. Dropping it restores the
cursor and raw mode during normal returns and panic unwinding. Use
`event::read()` for key input and resize notifications. The port uses
Crossterm and terminal_size for platform handling, rustyline for editing,
history and bracketed paste, and rpassword for hidden password entry.
`line_editor(true)?.readline("> ")` reads an editable prompt.
`ask_password(8)` asks for confirmation and enforces a minimum character count.

`version()` reports the crate's Git tag or commit and date, falling back to
its Cargo version outside a checkout. Set `ZLI_VERSION` and `ZLI_PROGNAME`
at build time to identify a consuming application. `print_version(true)`
includes compiler and target details.

### Profiling

```sh
cargo run --features profiling --bin grep -- --cpu-profile=cpu.pb --mem-profile=heap.json cargo README.md
```

Call `let _profile = flags.profile()?;` after parsing to start recording.
The optional `profiling` feature installs the DHAT global allocator, so avoid
combining it with a different global allocator. Heap output is DHAT JSON.
CPU sampling writes a pprof protobuf on Unix. Unix builds also finish the
profile on SIGINT, SIGTERM or SIGHUP. On Windows use the heap flag alone.
Without the feature, requesting a recording returns an unsupported error.

## Compatibility and development

The parser tests include the 63 cases from upstream's main flag table.
Rust uses typed handles and errors, local streams, event-driven resize handling
and scope guards. The earlier Go API and its private terminal implementation
are available in Git history. Regex syntax and diagnostics follow Rust's
regex crate. The grep demo reads UTF-8 lines and emits each match under `-o`.
Arguments following `--` stay literal, even if they look like grouped flags.

```sh
cargo fmt --all --check
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo test --locked
cargo test --all-features --locked
cargo doc --no-deps --open
```

Unix tests exercise interactive commands using pseudo-terminals.
The original [MIT license](https://github.com/Anvith-Kanchan/zli/blob/main/LICENSE) and attribution are retained.
