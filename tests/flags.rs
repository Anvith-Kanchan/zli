use zli::*;
fn vars<const N: usize>(pairs: [(&str, &str); N]) -> [(String, String); N] {
    pairs.map(|(k, v)| (k.into(), v.into()))
}
#[test]
fn command_resolution() {
    for (input, commands, expected) in [
        ("help", vec!["help", "helper"], "help"),
        ("hel", vec!["help", "heee"], "help"),
        ("usage", vec!["help", "usage=help"], "help"),
        ("CI", vec!["ci=commit", "commit"], "commit"),
        ("create", vec![], "create"),
    ] {
        let mut f = Flags::new(["prog", "-flag", input, "-db=x"]);
        assert_eq!(f.shift_command(&commands).unwrap(), expected);
        assert_eq!(f.args, ["-flag", "-db=x"]);
    }
    assert_eq!(
        Flags::new(["x", "-a"]).shift_command(&[]),
        Err(FlagError::NoCommand)
    );
    assert_eq!(
        Flags::new(["x", "help"]).shift_command(&["asd"]),
        Err(FlagError::UnknownCommand("help".into()))
    );
    let mut f = Flags::new(["x", "he"]);
    assert!(
        matches!(f.shift_command(&["help","heee"]),Err(FlagError::Ambiguous{matches,..}) if matches==["help","heee"])
    );
}
#[test]
fn two_pass_parse() {
    let mut f = Flags::new(["prog", "-global", "cmd", "-other"]);
    let global = f.bool(false, &["global"]);
    f.parse_with(ParseOptions {
        allow_unknown: true,
        ..Default::default()
    })
    .unwrap();
    assert!(global.is_set());
    let other = f.bool(false, &["other"]);
    f.parse().unwrap();
    assert!(other.is_set());
    assert_eq!(f.args, ["cmd"]);
}
#[test]
fn positional_bounds() {
    for (n, min, max, error) in [
        (2, 0, 0, ""),
        (1, 0, 1, ""),
        (
            2,
            0,
            1,
            "at most 1 positional argument accepted, but 2 given",
        ),
        (
            2,
            1,
            1,
            "exactly 1 positional argument required, but 2 given",
        ),
        (2, 1, 2, ""),
        (
            3,
            1,
            2,
            "between 1 and 2 positional arguments accepted, but 3 given",
        ),
        (3, 3, 0, ""),
        (
            2,
            3,
            0,
            "at least 3 positional arguments required, but 2 given",
        ),
    ] {
        let mut f = Flags::new(vec!["arg"; n + 1]);
        assert_eq!(
            f.parse_with(ParseOptions::positional(min, max))
                .err()
                .map(|e| e.to_string())
                .unwrap_or_default(),
            error
        );
    }
    assert!(
        Flags::new(["x", "arg"])
            .parse_with(ParseOptions::no_positional())
            .is_err()
    );
}
#[test]
fn sources_aliases_and_precedence() {
    let mut f = Flags::new([
        "prog",
        "--str1=cli",
        "-bool1",
        "-str-num.four=x",
        "-count",
        "-list=a, b",
        "-list=c",
    ]);
    let s = f.string("", &["str1"]);
    let b = f.bool(false, &["bool1"]);
    let alt = f.bool(false, &["bool2", "alt-bool2"]);
    let skip = f.bool(false, &["b"]);
    let three = f.string("", &["str-num.three"]);
    let four = f.string("", &["str-num.four"]);
    let count = f.int_counter(0, &["count"]);
    let list = f.string_list(vec![], &["list"]);
    let nums = f.int_list(vec![], &["numbers"]);
    let floats = f.float64(0., &["float"]);
    let wide = f.int64(0, &["wide"]);
    let small = f.int32(0, &["small"]);
    let truth = f.int_counter(0, &["truth"]);
    let err = f
        .parse_with_env(
            ParseOptions::from_env("xx_"),
            vars([
                ("XX_STR1", "env"),
                ("XX_BOOL1", "f"),
                ("XX_ALT_BOOL2", ""),
                ("XX_B", "true"),
                ("XX_STR_NUM_THREE", "third"),
                ("XX_STR_NUM_FOUR", "fourth"),
                ("XX_COUNT", "8"),
                ("XX_LIST", "a,b,d"),
                ("XX_NUMBERS", "1,0x10,010,-4"),
                ("XX_FLOAT", "5.3"),
                ("XX_WIDE", "-9_000_000_000"),
                ("XX_SMALL", "0b11"),
                ("XX_TRUTH", "t"),
                ("XX_TWO", "a"),
                ("XX_FOO", "b"),
                ("XXBAR", "x"),
                ("X_FOO", "x"),
            ]),
        )
        .unwrap_err();
    assert_eq!(
        err.to_string(),
        r#"unknown environment variables starting with "XX_": "XX_FOO", "XX_TWO""#
    );
    assert_eq!(s.get(), "cli");
    assert!(b.get());
    assert!(alt.get());
    assert_eq!(alt.source(), Source::Environment);
    assert!(!skip.is_set());
    assert_eq!(three.get(), "third");
    assert_eq!(four.get(), "x");
    assert_eq!(count.get(), 1);
    assert_eq!(list.strings_split(","), ["a", "b", "c"]);
    assert_eq!(nums.get(), [1, 16, 8, -4]);
    assert_eq!(floats.get(), 5.3);
    assert_eq!(wide.get(), -9_000_000_000);
    assert_eq!(small.get(), 3);
    assert_eq!(truth.get(), 1);
}
#[test]
fn env_invalid_values() {
    for (name, val) in [
        ("VERBOSE", "what"),
        ("WIDTH", "3.1"),
        ("WIDTH", "08"),
        ("WIDTH", "123_"),
        ("WIDTH", "_12"),
        ("WIDTH", "2147483648"),
    ] {
        let mut f = Flags::new(["prog"]);
        f.bool(false, &["verbose"]);
        f.int32(0, &["width"]);
        let err = f
            .parse_with_env(ParseOptions::from_env(""), vars([(name, val)]))
            .unwrap_err();
        assert!(matches!(err, FlagError::Invalid { .. }));
    }
}
#[test]
fn attached_value_and_separator() {
    let mut f = Flags::new(["app", "-vvw=42", "--", "-vv", "-w81", "--x=7", ""]);
    let v = f.int_counter(0, &["v"]);
    let w = f.int(0, &["w"]);
    f.parse().unwrap();
    assert_eq!((v.get(), w.get()), (2, 42));
    assert_eq!(f.args, ["-vv", "-w81", "--x=7", ""]);
}
#[test]
fn counter_overflow_is_an_error() {
    let mut f = Flags::new(["prog", "-v"]);
    f.int_counter(isize::MAX, &["v"]);
    assert!(matches!(f.parse(), Err(FlagError::Invalid { .. })));
}
#[test]
fn optional_value_distinguishes_default_and_empty() {
    let mut f = Flags::new(["prog", "--empty=", "--opt"]);
    let empty = f.string("default", &["empty"]);
    let opt = f.optional().string("default", &["opt"]);
    f.parse().unwrap();
    assert_eq!(empty.get(), "");
    assert!(empty.is_set());
    assert!(opt.is_set());
    assert_eq!(opt.get(), "default");
    assert_eq!(opt.replace("new".into()), "default");
    assert_eq!(opt.get(), "new");
}

#[test]
fn env_name_collisions_follow_registration_order() {
    let mut f = Flags::new(["app"]);
    let first = f.string("", &["first", "log.level"]);
    let second = f.string("", &["log-level"]);
    f.parse_with_env(
        ParseOptions::from_env("app"),
        vars([("APP_LOG_LEVEL", "info")]),
    )
    .unwrap();
    assert_eq!(first.get(), "info");
    assert_eq!(second.source(), Source::Default);

    let third = f.int(0, &["listen_port"]);
    f.parse_with_env(
        ParseOptions::from_env("app"),
        vars([("APP_LISTEN_PORT", "80")]),
    )
    .unwrap();
    assert_eq!(third.get(), 80);
}

#[test]
fn grouped_unicode_names_and_attached_values() {
    let mut f = Flags::new(["app", "-éé名=hé_llo", "--log_level=debug_mode"]);
    let count = f.int_counter(0, &["é"]);
    let name = f.string("", &["名"]);
    let level = f.string("", &["log-level"]);
    f.parse().unwrap();
    assert_eq!(count.get(), 2);
    assert_eq!(name.get(), "hé_llo");
    assert_eq!(level.get(), "debug_mode");
}
