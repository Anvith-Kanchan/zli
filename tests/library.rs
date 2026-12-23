use std::{
    fs::File,
    io::{Read, Write},
};
use zli::*;

#[test]
fn upstream_color_vectors() {
    for (color, seq) in [
        (BOLD, "1"),
        (UNDERLINE, "4"),
        (BOLD | UNDERLINE, "1;4"),
        (BLACK | BLACK.bg(), "30;40"),
        (WHITE.brighten(1) | WHITE.brighten(1).bg(), "97;107"),
        (color256(0) | color256(0).bg(), "38;5;0;48;5;0"),
        (color256(255) | color256(255).bg(), "38;5;255;48;5;255"),
        (
            color_hex("#678") | color_hex("#abc").bg(),
            "38;2;102;119;136;48;2;170;187;204",
        ),
        (RED, "31"),
        (BOLD | RED, "1;31"),
        (RED | UNDERLINE, "4;31"),
        (GREEN.bg(), "42"),
        (GREEN.bg() | BOLD, "1;42"),
        (GREEN.bg().brighten(1) | RED, "31;102"),
        (color256(99) | RED.bg() | BOLD | UNDERLINE, "1;4;38;5;99;41"),
        (
            BOLD | DIM
                | ITALIC
                | UNDERLINE
                | UNDERCURL
                | OVERLINE
                | REVERSE
                | CONCEALED
                | STRIKE_OUT,
            "1;2;3;4;4:3;53;7;8;9",
        ),
        (BOLD.bg(), "1"),
        (RED.bg().bg(), "41"),
    ] {
        assert_eq!(color.escape(false), "");
        assert_eq!(color.paint("Hello", false), "Hello");
        assert_eq!(color.escape(true), format!("\x1b[{seq}m"));
        let s = color.paint("Hello", true);
        assert_eq!(s, format!("\x1b[{seq}mHello\x1b[0m"));
        assert_eq!(decolor(&s), "Hello");
    }
    assert_eq!(RESET.escape(true), "\x1b[0m");
    assert_eq!(RESET.paint("x", true), "x");
    assert_eq!(decolor("\x1b[Kremain"), "\x1b[Kremain");
}
#[test]
fn invalid_and_valid_hex() {
    for s in [
        "chucknorris",
        "#12",
        "#1234",
        "#12345",
        "#1234567",
        "#12345678",
        "#123456789",
        "#1234567890",
        "#éa",
    ] {
        assert_eq!(color_hex(s), COLOR_ERROR);
        assert_eq!(color_hex(s).escape(true), "");
        assert_eq!(
            color_hex(s).paint("Hello", true),
            "(zli.Color ERROR invalid hex color)Hello"
        );
    }
    assert_eq!(color_hex("f44"), color_hex("#FF4444"));
}
#[test]
fn brightness_limits() {
    assert_eq!(color256(20).brighten(20), color256(50));
    assert_eq!(color256(255).brighten(i32::MIN), color256(232));
    assert_eq!(rgb(10, 40, 80).brighten(300), rgb(185, 215, 255));
    assert_eq!(rgb(10, 40, 80).brighten(-300), rgb(0, 30, 70));
    for i in 0..=255 {
        let c = color256(i);
        for n in [i32::MIN, -4, 0, 4, i32::MAX] {
            assert_eq!(c.bg().brighten(n), c.brighten(n).bg());
            assert_eq!(
                (BOLD | RED | c.bg()).brighten(n),
                BOLD | RED | c.brighten(n).bg()
            );
        }
    }
}
#[test]
fn usage_output() {
    let mut u = Usage {
        program: "example".into(),
        colors: true,
        ..Default::default()
    };
    assert_eq!(
        u.format(
            USAGE_HEADERS,
            "\nHello:\n  text:\n\ns p:\n\ns-p:\nNo blank line:\n\n"
        ),
        "\n\x1b[1mHello:\x1b[0m\n  text:\n\n\x1b[1ms p:\x1b[0m\n\n\x1b[1ms-p:\x1b[0m\nNo blank line:\n\n"
    );
    assert_eq!(
        u.format(
            USAGE_FLAGS,
            "Hello, -flag\n-flag-name, --flag\n-flag=foo\nhyphen-word."
        ),
        "Hello, \x1b[4m-flag\x1b[0m\n\x1b[4m-flag-name\x1b[0m, \x1b[4m--flag\x1b[0m\n\x1b[4m-flag=foo\x1b[0m\nhyphen-word."
    );
    u.colors = false;
    assert_eq!(u.format(USAGE_ALL, "  %(prog) -x  "), "example -x\n");
}
#[test]
fn input_arguments() {
    for (input, sep, want) in [
        ("", "", vec![]),
        ("", "\n ", vec![]),
        ("a", "", vec!["a"]),
        ("a\nb c", "", vec!["a\nb c"]),
        (" a b  c ", " ", vec!["a", "b", "c"]),
        ("aa\0bb", "\0", vec!["aa", "bb"]),
        ("a\nb\n", "\n", vec!["a", "b"]),
    ] {
        let mut cli = test("demo", input);
        assert_eq!(cli.input_or_args(vec![], sep, false).unwrap(), want);
        assert!(cli.stderr.is_empty());
    }
    let mut cli = test("demo", "unchanged");
    cli.interactive_in = true;
    assert_eq!(
        cli.input_or_args(vec!["arg".into()], "", false).unwrap(),
        ["arg"]
    );
    assert_eq!(cli.input_or_args(vec![], "", false).unwrap(), ["unchanged"]);
    assert_eq!(cli.stderr, b"demo: reading from stdin...\r");
}
#[test]
fn stream_and_files() {
    for path in ["", "-"] {
        let mut cli = test("demo", "x\ny");
        let mut data = String::new();
        cli.input_or_file(path, true)
            .unwrap()
            .read_to_string(&mut data)
            .unwrap();
        cli.output_or_file(path, |_| panic!())
            .unwrap()
            .write_all(data.as_bytes())
            .unwrap();
        assert_eq!(cli.stdout, b"x\ny");
    }
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("out");
    let name = file.to_str().unwrap();
    output_or_file(name, |p| File::create_new(p))
        .unwrap()
        .write_all(b"test")
        .unwrap();
    assert!(output_or_file(name, |p| File::create_new(p)).is_err());
    assert_eq!(
        std::io::read_to_string(input_or_file(name, true).unwrap()).unwrap(),
        "test"
    );
}
#[test]
fn diagnostics_and_exit() {
    let mut cli = test("demo", "");
    cli.exit_code = 7;
    let status: Result<(), u8> = cli.fatal(format_args!("value {}", 42));
    assert_eq!(status, Err(7));
    assert_eq!(cli.stderr, b"demo: value 42\n");
    let exit = TestExit::default();
    let unrelated = TestExit::default();
    assert_eq!(
        exit.catch(|| {
            let _ = unrelated.catch(|| exit.exit(4));
            panic!("continued")
        }),
        Err(4)
    );
    assert_eq!(exit.catch(|| 5), Ok(5));
}
#[test]
fn password_retries() {
    let mut inputs = ["x", "abc", "bad", "abc", "abc"].into_iter();
    let mut out = Vec::new();
    assert_eq!(
        confirm_password(3, &mut out, || Ok(inputs.next().unwrap().into())).unwrap(),
        "abc"
    );
    let out = String::from_utf8(out).unwrap();
    assert!(out.contains("Need at least 3"));
    assert!(out.contains("did not match"));
    assert!(!out.contains("abc"));
}
#[test]
fn build_metadata() {
    let mut v = vec![];
    write_version(&mut v, true).unwrap();
    let v = String::from_utf8(v).unwrap();
    assert!(v.contains(version()));
    assert!(v.contains("target:"));
    assert!(v.contains("rustc"));
}
#[test]
fn line_editing_history() {
    use zli::editor::history::History;
    let mut editor = line_editor(true).unwrap();
    for i in 0..105 {
        editor.add_history_entry(format!("line {i}")).unwrap();
    }
    assert_eq!(editor.history().len(), 100);
    assert_eq!(&editor.history()[0], "line 5");
}

#[test]
fn sgr_scanner_matches_previous_regex() {
    let reference = regex::Regex::new(r"\x1b\[[0-9;:]*m").unwrap();
    let parts = [
        "",
        "abc",
        "नमस्ते",
        "🙂",
        "\x1b",
        "\x1b[",
        "\x1b[m",
        "\x1b[0m",
        "\x1b[4:3m",
        "\x1b[38;2;1;2;3m",
        "\x1b[1;2",
        "\x1b[?25l",
        "\x1b[2K",
        "\x1b[1;2\x1b[0m",
        "\x1b[1;2ém",
        "\x1b]0;title\x07",
        "m",
    ];
    let long_text = "🌿".repeat(40);
    for a in parts {
        for b in parts {
            for suffix in ["", long_text.as_str()] {
                let input = format!("{a}{suffix}{b}");
                assert_eq!(
                    decolor(&input),
                    reference.replace_all(&input, ""),
                    "{input:?}"
                );
            }
        }
    }
}

#[test]
fn sgr_serialization_covers_the_full_palette() {
    for i in 0..=255 {
        let style = UNDERCURL | OVERLINE | color256(i) | rgb(255, i, 0).bg();
        let prefix = format!("\x1b[4:3;53;38;5;{i};48;2;255;{i};0m");
        assert_eq!(style.escape(true), prefix);
        assert_eq!(style.paint("λ", true), format!("{prefix}λ\x1b[0m"));
    }
}
