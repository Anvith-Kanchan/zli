#![doc = include_str!("../flag.md")]
//! Typed, interspersed command-line options.
use std::{
    borrow::Cow,
    cell::{Cell, RefCell},
    collections::HashMap,
    fmt,
    path::Path,
    rc::Rc,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FlagError {
    Unknown(String),
    Duplicate(String),
    Missing(String),
    Invalid {
        flag: String,
        reason: String,
    },
    Positional {
        min: usize,
        max: Option<usize>,
        given: usize,
    },
    UnknownEnv {
        prefix: String,
        vars: Vec<String>,
    },
    NoCommand,
    UnknownCommand(String),
    Ambiguous {
        command: String,
        matches: Vec<String>,
    },
}
impl std::error::Error for FlagError {}
fn quoted(list: &[String]) -> String {
    list.iter()
        .map(|s| format!("{s:?}"))
        .collect::<Vec<_>>()
        .join(", ")
}
impl fmt::Display for FlagError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use FlagError::*;
        match self {
            Unknown(s) => write!(f, "unknown flag: {s:?}"),
            Duplicate(s) => write!(f, "flag given more than once: {s:?}"),
            Missing(s) => write!(f, "{s}: needs an argument"),
            Invalid { flag, reason } => write!(f, "{flag}: {reason}"),
            UnknownEnv { prefix, vars } => write!(
                f,
                "unknown environment variables starting with {prefix:?}: {}",
                quoted(vars)
            ),
            NoCommand => write!(f, "no command given"),
            UnknownCommand(s) => write!(f, "unknown command: {s:?}"),
            Ambiguous { command, matches } => write!(
                f,
                "ambiguous command: {command:?}; matches: {}",
                quoted(matches)
            ),
            Positional { min, max, given } => {
                let noun = |n| if n == 1 { "argument" } else { "arguments" };
                match max {
                    Some(m) if min == m => {
                        write!(f, "exactly {m} positional {} required", noun(*m))?
                    }
                    Some(m) if *min == 0 => {
                        write!(f, "at most {m} positional {} accepted", noun(*m))?
                    }
                    Some(m) => write!(f, "between {min} and {m} positional arguments accepted")?,
                    None => write!(f, "at least {min} positional {} required", noun(*min))?,
                }
                write!(f, ", but {given} given")
            }
        }
    }
}

/// Per-pass configuration. Use Some(0) as the maximum to forbid positionals.
#[derive(Default, Clone, Debug)]
pub struct ParseOptions<'a> {
    pub allow_unknown: bool,
    pub allow_multiple: bool,
    pub min: usize,
    pub max: Option<usize>,
    pub env_prefix: Option<&'a str>,
}
impl<'a> ParseOptions<'a> {
    pub fn positional(min: usize, max: usize) -> Self {
        Self {
            min,
            max: (max != 0).then_some(max),
            ..Self::default()
        }
    }
    pub fn no_positional() -> Self {
        Self {
            max: Some(0),
            ..Self::default()
        }
    }
    pub fn from_env(prefix: &'a str) -> Self {
        Self {
            env_prefix: Some(prefix),
            ..Self::default()
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Default,
    Environment,
    CommandLine,
}
/// An owned handle that remains valid after the parser is dropped.
#[derive(Clone, Debug)]
pub struct Flag<T> {
    value: Rc<RefCell<T>>,
    source: Rc<Cell<Source>>,
}
impl<T> Flag<T> {
    pub fn get(&self) -> T
    where
        T: Clone,
    {
        self.value.borrow().clone()
    }
    pub fn source(&self) -> Source {
        self.source.get()
    }
    pub fn is_set(&self) -> bool {
        self.source() != Source::Default
    }
    pub fn replace(&self, value: T) -> T {
        self.value.replace(value)
    }
}
impl Flag<Vec<String>> {
    pub fn strings_split(&self, sep: &str) -> Vec<String> {
        self.value
            .borrow()
            .iter()
            .flat_map(|s| s.split(sep))
            .map(|s| s.trim().to_owned())
            .collect()
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Switch,
    Counter,
    Scalar,
    List,
}
type Setter = Box<dyn Fn(Option<&str>, Source) -> Result<(), String>>;
struct Definition {
    kind: Kind,
    optional: bool,
    source: Rc<Cell<Source>>,
    set: Setter,
}
impl Definition {
    fn takes_value(&self) -> bool {
        matches!(self.kind, Kind::Scalar | Kind::List)
    }
}

fn normalize(s: &str) -> Cow<'_, str> {
    let name = s.trim_start_matches('-');
    if name.contains('_') {
        Cow::Owned(name.replace('_', "-"))
    } else {
        Cow::Borrowed(name)
    }
}
fn env_name(s: &str) -> String {
    s.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_uppercase()
            } else {
                '_'
            }
        })
        .collect()
}
fn boolean(v: &str) -> Option<bool> {
    match v.to_ascii_lowercase().as_str() {
        "" | "1" | "t" | "true" => Some(true),
        "0" | "f" | "false" => Some(false),
        _ => None,
    }
}
const SYNTAX: &str = "invalid syntax (must be a number)";
const RANGE: &str = "value out of range (must be a number)";
fn integer(s: &str) -> Result<i64, String> {
    let negative = s.starts_with('-');
    let abs = s.strip_prefix(['-', '+']).unwrap_or(s);
    let (base, digits) = match abs.as_bytes() {
        [b'0', b'x' | b'X', ..] => (16, &abs[2..]),
        [b'0', b'o' | b'O', ..] => (8, &abs[2..]),
        [b'0', b'b' | b'B', ..] => (2, &abs[2..]),
        [b'0', ..] => (8, abs),
        _ => (10, abs),
    };
    let digits = if digits.len() != abs.len() {
        digits.strip_prefix('_').unwrap_or(digits)
    } else {
        digits
    };
    if digits
        .split('_')
        .any(|part| part.is_empty() || !part.chars().all(|c| c.is_digit(base)))
    {
        return Err(SYNTAX.into());
    }
    let digits = digits.replace('_', "");
    let signed = if negative {
        format!("-{digits}")
    } else {
        digits
    };
    i64::from_str_radix(&signed, base).map_err(|_| RANGE.into())
}
fn float(s: &str) -> Result<f64, String> {
    let bytes = s.as_bytes();
    for (i, &b) in bytes.iter().enumerate() {
        if b == b'_'
            && (i == 0
                || !bytes[i - 1].is_ascii_digit()
                || !bytes.get(i + 1).is_some_and(u8::is_ascii_digit))
        {
            return Err(SYNTAX.into());
        }
    }
    let x = s.replace('_', "").parse::<f64>().map_err(|_| SYNTAX)?;
    if x.is_infinite() && !s.to_ascii_lowercase().contains("inf") {
        return Err(RANGE.into());
    }
    Ok(x)
}

/// Register flags, then parse one or more passes over the remaining arguments.
pub struct Flags {
    pub program: String,
    pub args: Vec<String>,
    defs: Vec<Definition>,
    names: HashMap<String, usize>,
    optional: bool,
    pub(crate) profiles: Option<(Flag<String>, Flag<String>)>,
}
impl Flags {
    pub fn new(args: impl IntoIterator<Item = impl Into<String>>) -> Self {
        let mut args = args.into_iter().map(Into::into);
        let argv0: String = args.next().unwrap_or_default();
        let program = Path::new(&argv0)
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        Self {
            program,
            args: args.collect(),
            defs: Vec::with_capacity(6),
            names: HashMap::with_capacity(12),
            optional: false,
            profiles: None,
        }
    }
    pub fn shift(&mut self) -> Option<String> {
        (!self.args.is_empty()).then(|| self.args.remove(0))
    }
    pub fn shift_command(&mut self, commands: &[&str]) -> Result<String, FlagError> {
        let i = self
            .args
            .iter()
            .position(|a| !a.starts_with('-') && !a.contains('='))
            .ok_or(FlagError::NoCommand)?;
        let command = self.args.remove(i).to_lowercase();
        if command.is_empty() {
            return Err(FlagError::NoCommand);
        }
        if commands.is_empty() || commands.contains(&command.as_str()) {
            return Ok(command);
        }
        let mut matches = Vec::new();
        for raw in commands {
            let (name, target) = raw.split_once('=').unwrap_or((raw, raw));
            if name == command {
                return Ok(target.into());
            }
            if name.starts_with(&command) && !matches.iter().any(|s| s == target) {
                matches.push(target.to_owned())
            }
        }
        match matches.len() {
            0 => Err(FlagError::UnknownCommand(command)),
            1 => Ok(matches.remove(0)),
            _ => Err(FlagError::Ambiguous { command, matches }),
        }
    }
    /// Apply only to the next registration.
    pub fn optional(&mut self) -> &mut Self {
        self.optional = true;
        self
    }
    fn register<T: 'static>(
        &mut self,
        default: T,
        names: &[&str],
        kind: Kind,
        update: impl Fn(&mut T, Option<&str>, Source, Source) -> Result<(), String> + 'static,
    ) -> Flag<T> {
        assert!(!names.is_empty(), "at least one flag name is required");
        let id = self.defs.len();
        for raw in names {
            let name = normalize(raw);
            assert!(!name.is_empty() && !name.contains('='), "invalid flag name");
            self.names.entry(name.into_owned()).or_insert(id);
        }
        let value = Rc::new(RefCell::new(default));
        let source = Rc::new(Cell::new(Source::Default));
        let handle = Flag {
            value: value.clone(),
            source: source.clone(),
        };
        let old = source.clone();
        let set = Box::new(move |arg: Option<&str>, new| {
            update(&mut *value.borrow_mut(), arg, old.get(), new)?;
            old.set(new);
            Ok(())
        });
        self.defs.push(Definition {
            kind,
            source,
            optional: std::mem::take(&mut self.optional),
            set,
        });
        handle
    }
    fn scalar<T: 'static>(
        &mut self,
        d: T,
        n: &[&str],
        convert: fn(&str) -> Result<T, String>,
    ) -> Flag<T> {
        self.register(d, n, Kind::Scalar, move |out, v, _, _| {
            if let Some(v) = v {
                *out = convert(v)?
            }
            Ok(())
        })
    }
    pub fn string(&mut self, d: impl Into<String>, n: &[&str]) -> Flag<String> {
        self.scalar(d.into(), n, |v| Ok(v.into()))
    }
    pub fn int(&mut self, d: isize, n: &[&str]) -> Flag<isize> {
        self.scalar(d, n, |s| integer(s)?.try_into().map_err(|_| RANGE.into()))
    }
    pub fn int32(&mut self, d: i32, n: &[&str]) -> Flag<i32> {
        self.scalar(d, n, |s| integer(s)?.try_into().map_err(|_| RANGE.into()))
    }
    pub fn int64(&mut self, d: i64, n: &[&str]) -> Flag<i64> {
        self.scalar(d, n, integer)
    }
    pub fn float64(&mut self, d: f64, n: &[&str]) -> Flag<f64> {
        self.scalar(d, n, float)
    }
    pub fn bool(&mut self, d: bool, n: &[&str]) -> Flag<bool> {
        self.register(d, n, Kind::Switch, |out, v, _, new| {
            *out = if new == Source::Environment {
                let s = v.unwrap_or_default();
                boolean(s).ok_or_else(|| format!("invalid value {s:?} for boolean"))?
            } else {
                true
            };
            Ok(())
        })
    }
    pub fn int_counter(&mut self, d: isize, n: &[&str]) -> Flag<isize> {
        self.register(d, n, Kind::Counter, |out, v, old, new| {
            *out = if new == Source::Environment {
                let s = v.unwrap_or_default();
                match boolean(s) {
                    Some(b) => b as isize,
                    None => integer(s)?.try_into().map_err(|_| RANGE)?,
                }
            } else if old == Source::Environment {
                1
            } else {
                out.checked_add(1).ok_or(RANGE)?
            };
            Ok(())
        })
    }
    fn list<T: 'static>(
        &mut self,
        d: Vec<T>,
        n: &[&str],
        convert: fn(&str) -> Result<T, String>,
    ) -> Flag<Vec<T>> {
        self.register(d, n, Kind::List, move |out, v, old, new| {
            if let Some(s) = v {
                if new == Source::Environment {
                    *out = s.split(',').map(convert).collect::<Result<_, _>>()?
                } else {
                    let val = convert(s)?;
                    if old != Source::CommandLine {
                        out.clear()
                    }
                    out.push(val)
                }
            }
            Ok(())
        })
    }
    pub fn string_list(&mut self, d: Vec<String>, n: &[&str]) -> Flag<Vec<String>> {
        self.list(d, n, |v| Ok(v.into()))
    }
    pub fn int_list(&mut self, d: Vec<isize>, n: &[&str]) -> Flag<Vec<isize>> {
        self.list(d, n, |s| integer(s)?.try_into().map_err(|_| RANGE.into()))
    }

    fn environment(
        &self,
        prefix: &str,
        vars: impl IntoIterator<Item = (String, String)>,
    ) -> Result<Option<FlagError>, FlagError> {
        let prefix = if prefix.is_empty() {
            String::new()
        } else {
            format!("{}_", prefix.trim_end_matches('_').to_uppercase())
        };
        // Only environment-aware passes need this second index. Distinct
        // aliases can normalize to one variable. First registration wins.
        let mut env = HashMap::with_capacity(self.names.len());
        for (alias, &id) in &self.names {
            let entry = env.entry(env_name(alias)).or_insert(id);
            *entry = (*entry).min(id);
        }
        let mut unknown = vec![];
        for (key, val) in vars {
            let key = key.to_uppercase().replace('-', "_");
            let Some(name) = key.strip_prefix(&prefix) else {
                continue;
            };
            if name.len() < 2 {
                continue;
            }
            let Some(&id) = env.get(name) else {
                unknown.push(key);
                continue;
            };
            let def = &self.defs[id];
            if def.source.get() == Source::CommandLine {
                continue;
            }
            (def.set)(Some(&val), Source::Environment).map_err(|reason| FlagError::Invalid {
                flag: format!("environment variable {key:?}"),
                reason: format!("{name}: {reason}"),
            })?;
        }
        unknown.sort();
        Ok((!unknown.is_empty()).then_some(FlagError::UnknownEnv {
            prefix,
            vars: unknown,
        }))
    }

    // Resolve a whole group before applying it, so unknown groups stay intact.
    fn resolve<'a>(&self, arg: &'a str) -> Option<Vec<(usize, Option<&'a str>)>> {
        let (name, inline) = arg
            .split_once('=')
            .map_or((arg, None), |(k, v)| (k, Some(v)));
        if let Some(&id) = self.names.get(normalize(name).as_ref()) {
            return Some(vec![(id, inline)]);
        }
        if arg.starts_with("--") {
            return None;
        }
        let mut group = vec![];
        let mut tail = &arg[1..];
        while let Some(c) = tail.chars().next() {
            let (short, rest) = tail.split_at(c.len_utf8());
            let id = *self.names.get(short)?;
            tail = rest;
            if self.defs[id].takes_value() {
                group.push((
                    id,
                    (!tail.is_empty()).then(|| tail.strip_prefix('=').unwrap_or(tail)),
                ));
                break;
            }
            group.push((id, None));
        }
        Some(group)
    }
    pub fn parse(&mut self) -> Result<(), FlagError> {
        self.parse_with(ParseOptions::default())
    }
    pub fn parse_with(&mut self, opt: ParseOptions<'_>) -> Result<(), FlagError> {
        // vars_os() snapshots the whole environment even if never iterated.
        if opt.env_prefix.is_none() {
            return self.parse_with_env(opt, std::iter::empty());
        }
        self.parse_with_env(
            opt,
            std::env::vars_os()
                .filter_map(|(k, v)| Some((k.into_string().ok()?, v.into_string().ok()?))),
        )
    }
    /// Supply environment entries directly for deterministic tests.
    pub fn parse_with_env(
        &mut self,
        opt: ParseOptions<'_>,
        vars: impl IntoIterator<Item = (String, String)>,
    ) -> Result<(), FlagError> {
        let warning = if let Some(prefix) = opt.env_prefix {
            self.environment(prefix, vars)?
        } else {
            None
        };
        if self.profiles.is_none() {
            self.optional = false;
            let cpu = self.string("", &["cpuprofile", "cpu-profile"]);
            let heap = self.string("", &["memprofile", "mem-profile"]);
            self.profiles = Some((cpu, heap));
        }
        let mut pos = vec![];
        let mut args = self.args.iter().peekable();
        while let Some(arg) = args.next() {
            if arg == "--" {
                pos.extend(args.cloned());
                break;
            }
            if !arg.starts_with('-') || arg == "-" {
                pos.push(arg.clone());
                continue;
            }
            let Some(group) = self.resolve(arg) else {
                if opt.allow_unknown {
                    pos.push(arg.clone());
                    continue;
                }
                return Err(FlagError::Unknown(arg.clone()));
            };
            for (id, mut value) in group {
                let def = &self.defs[id];
                if !opt.allow_multiple
                    && def.kind == Kind::Scalar
                    && def.source.get() == Source::CommandLine
                {
                    return Err(FlagError::Duplicate(arg.clone()));
                }
                if def.takes_value() && value.is_none() {
                    match args.peek() {
                        Some(next) if !next.starts_with('-') || next.as_str() == "-" => {
                            value = args.next().map(String::as_str)
                        }
                        None if !def.optional => return Err(FlagError::Missing(arg.clone())),
                        _ => {}
                    }
                }
                (def.set)(value, Source::CommandLine).map_err(|reason| FlagError::Invalid {
                    flag: arg.clone(),
                    reason,
                })?;
            }
        }
        if pos.len() < opt.min || opt.max.is_some_and(|n| pos.len() > n) {
            return Err(FlagError::Positional {
                min: opt.min,
                max: opt.max,
                given: pos.len(),
            });
        }
        self.args = pos;
        warning.map_or(Ok(()), Err)
    }
}
