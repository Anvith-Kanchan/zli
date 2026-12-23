# Parsing arguments with zli

Register options on a mutable `Flags` value. Each registration returns an
owned `Flag<T>`. Read it with `get()`, check presence with `is_set()`, and
use `source()` to tell defaults, the environment and the command line apart.

| Registration | Value | Repeated occurrences |
| --- | --- | --- |
| `bool` | bool | Set to true |
| `int_counter` | isize | Increment for every occurrence |
| `int`, `int32`, `int64` | isize, i32, i64 | Reject duplicates by default |
| `float64`, `string` | f64, String | Reject duplicates by default |
| `int_list`, `string_list` | Vec of isize or String | Append in order |

## Syntax

- Single and double dashes both work for named flags. Hyphens and underscores
  are interchangeable in names. Names are case sensitive.
- Exact names win over groups. Only a single dash permits grouping. With
  switches `a` and `b` and integer `w`, `-abw80` means `-a -b -w 80`.
- Values can follow a space or an equals sign. Use `-w=-1` for a negative
  number. Integers support separators, binary, octal and hexadecimal prefixes.
- A single dash is a value or a positional argument. A double dash ends
  parsing. Other positional arguments may appear anywhere.
- `optional()` affects just the next registration. A bare optional flag keeps
  its value. An explicit `--name=` provides an empty string. As in the Go
  parser, a subsequent flag is never consumed as a separate value.
- Set `allow_multiple` to accept repeated scalar flags and keep the latest
  supplied value. For lists, the first CLI value replaces any inherited list.
  `strings_split(",")` also splits and trims comma-separated items.

## Defaults from the environment

```rust
use zli::{Flags, ParseOptions};
let mut f = Flags::new(["example", "-v", "--port=9090"]);
let port = f.int(80, &["port"]);
let verbose = f.int_counter(0, &["v", "verbose"]);
let tags = f.string_list(vec![], &["tag-list"]);
let vars = [("APP_PORT".into(), "8080".into()), ("APP_TAG_LIST".into(), "a,b".into())];
f.parse_with_env(ParseOptions::from_env("app"), vars)?;
assert_eq!((port.get(), verbose.get()), (9090, 1));
assert_eq!(tags.get(), ["a", "b"]);
# Ok::<(), zli::FlagError>(())
```

Use `parse_with(ParseOptions::from_env("APP"))` for the real environment.
Names longer than one character are eligible, including aliases. Punctuation
becomes underscores. Boolean values accept an empty string, 1, t or true for
enabled and 0, f or false for disabled. Environment lists split on commas.
CLI counters start from zero when overriding an environment value.
`FlagError::UnknownEnv` is reported after processing all valid options.
Other errors can leave partially updated handles.

## Subcommands

```rust
use zli::{Flags, ParseOptions};
let mut f = Flags::new(["app", "-v", "ci", "--message=ready"]);
let verbose = f.bool(false, &["v"]);
f.parse_with(ParseOptions { allow_unknown: true, ..Default::default() })?;
let cmd = f.shift_command(&["commit", "ci=commit", "checkout"])?;
assert_eq!(cmd, "commit");
let message = f.string("", &["m", "message"]);
f.parse_with(ParseOptions::no_positional())?;
assert!(verbose.get());
assert_eq!(message.get(), "ready");
# Ok::<(), zli::FlagError>(())
```

`shift()` pops the next token. `shift_command()` skips flag-shaped tokens
and assignments and resolves unambiguous prefixes. Parse global options first
when their values are separate tokens. `ParseOptions::positional(min, max)`
treats zero as an unbounded maximum. Use `no_positional()` to reject all
remaining arguments.
