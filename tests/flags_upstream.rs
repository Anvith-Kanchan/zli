// Translated test vectors from arp242/zli at 2d12e8b (MIT).
use zli::{Flags, ParseOptions};
#[test]
fn case_nil_args() {
    let mut f = Flags::new(Vec::<String>::new());
    let v0 = f.bool(false, &["b"]);
    let result = f.parse();
    result.unwrap();
    assert!(!v0.get());
    assert_eq!(f.args.len(), 0);
}
#[test]
fn case_empty_args() {
    let mut f = Flags::new(Vec::<String>::new());
    let v0 = f.bool(false, &["b"]);
    let result = f.parse();
    result.unwrap();
    assert!(!v0.get());
    assert_eq!(f.args.len(), 0);
}
#[test]
fn case_prog_name() {
    let mut f = Flags::new(["progname"]);
    let v0 = f.bool(false, &["b"]);
    let result = f.parse();
    result.unwrap();
    assert!(!v0.get());
    assert_eq!(f.args.len(), 0);
}
#[test]
fn case_1_arg() {
    let mut f = Flags::new(["progname", "pos1"]);
    let v0 = f.string("", &["s"]);
    let result = f.parse();
    result.unwrap();
    assert_eq!(v0.get(), "");
    assert_eq!(f.args.len(), 1);
    assert_eq!(f.args.join(" "), "pos1");
}
#[test]
fn case_args_with_space() {
    let mut f = Flags::new(["progname", "pos1", "pos 2", "pos\n3"]);
    let v0 = f.string("", &["s"]);
    let result = f.parse();
    result.unwrap();
    assert_eq!(v0.get(), "");
    assert_eq!(f.args.len(), 3);
    assert_eq!(f.args.join(" "), "pos1 pos 2 pos\n3");
}
#[test]
fn case_after_flag() {
    let mut f = Flags::new(["progname", "-s", "arg", "pos 1", "pos 2"]);
    let v0 = f.string("", &["s"]);
    let result = f.parse();
    result.unwrap();
    assert_eq!(v0.get(), "arg");
    assert_eq!(f.args.len(), 2);
    assert_eq!(f.args.join(" "), "pos 1 pos 2");
}
#[test]
fn case_before_flag() {
    let mut f = Flags::new(["progname", "pos 1", "pos 2", "-s", "arg"]);
    let v0 = f.string("", &["s"]);
    let result = f.parse();
    result.unwrap();
    assert_eq!(v0.get(), "arg");
    assert_eq!(f.args.len(), 2);
    assert_eq!(f.args.join(" "), "pos 1 pos 2");
}
#[test]
fn case_before_and_after_flag() {
    let mut f = Flags::new(["progname", "pos 1", "-s", "arg", "pos 2"]);
    let v0 = f.string("", &["s"]);
    let result = f.parse();
    result.unwrap();
    assert_eq!(v0.get(), "arg");
    assert_eq!(f.args.len(), 2);
    assert_eq!(f.args.join(" "), "pos 1 pos 2");
}
#[test]
fn case_single_is_a_valid_argument() {
    let mut f = Flags::new(["progname", "-s", "-", "-"]);
    let v0 = f.string("", &["s"]);
    let result = f.parse();
    result.unwrap();
    assert_eq!(v0.get(), "-");
    assert_eq!(f.args.len(), 1);
    assert_eq!(f.args.join(" "), "-");
}
#[test]
fn case_bool() {
    let mut f = Flags::new(["prog", "-b", "--"]);
    let v0 = f.bool(false, &["b"]);
    let result = f.parse();
    result.unwrap();
    assert!(v0.get());
    assert_eq!(f.args.len(), 0);
}
#[test]
fn case_bool_2() {
    let mut f = Flags::new(["prog", "-b"]);
    let v0 = f.bool(false, &["b"]);
    let result = f.parse();
    result.unwrap();
    assert!(v0.get());
    assert_eq!(f.args.len(), 0);
}
#[test]
fn case_string() {
    let mut f = Flags::new(["prog", "-s", "val"]);
    let v0 = f.string("", &["s"]);
    let result = f.parse();
    result.unwrap();
    assert_eq!(v0.get(), "val");
    assert_eq!(f.args.len(), 0);
}
#[test]
fn case_int() {
    let mut f = Flags::new(["prog", "-i", "42"]);
    let v0 = f.int(0, &["i"]);
    let result = f.parse();
    result.unwrap();
    assert_eq!(v0.get(), 42);
    assert_eq!(f.args.len(), 0);
}
#[test]
fn case_int64() {
    let mut f = Flags::new(["prog", "-i", "42"]);
    let v0 = f.int64(0, &["i"]);
    let result = f.parse();
    result.unwrap();
    assert_eq!(v0.get(), 42);
    assert_eq!(f.args.len(), 0);
}
#[test]
fn case_int64_2() {
    let mut f = Flags::new(["prog", "-i", "1_000_000"]);
    let v0 = f.int64(0, &["i"]);
    let result = f.parse();
    result.unwrap();
    assert_eq!(v0.get(), 1000000);
    assert_eq!(f.args.len(), 0);
}
#[test]
fn case_int64_3() {
    let mut f = Flags::new(["prog", "-i", "0x10"]);
    let v0 = f.int64(0, &["i"]);
    let result = f.parse();
    result.unwrap();
    assert_eq!(v0.get(), 16);
    assert_eq!(f.args.len(), 0);
}
#[test]
fn case_float64() {
    let mut f = Flags::new(["prog", "-i", "42.666"]);
    let v0 = f.float64(0.0, &["i"]);
    let result = f.parse();
    result.unwrap();
    assert_eq!(v0.get(), 42.666000);
    assert_eq!(f.args.len(), 0);
}
#[test]
fn case_intcounter() {
    let mut f = Flags::new(["prog", "-i", "-i", "-i"]);
    let v0 = f.int_counter(0, &["i"]);
    let result = f.parse();
    result.unwrap();
    assert_eq!(v0.get(), 3);
    assert_eq!(f.args.len(), 0);
}
#[test]
fn case_stringlist() {
    let mut f = Flags::new(["prog", "-s", "a", "-s", "b", "-s", "c"]);
    let v0 = f.string_list(vec![], &["s"]);
    let result = f.parse();
    result.unwrap();
    assert_eq!(v0.get(), ["a", "b", "c"]);
    assert_eq!(f.args.len(), 0);
}
#[test]
fn case_intlist() {
    let mut f = Flags::new(["prog", "-s", "1", "-s", "3", "-s", "5"]);
    let v0 = f.int_list(vec![], &["s"]);
    let result = f.parse();
    result.unwrap();
    assert_eq!(v0.get(), [1, 3, 5]);
    assert_eq!(f.args.len(), 0);
}
#[test]
fn case_unknown() {
    let mut f = Flags::new(["prog", "-x"]);
    let v0 = f.string("", &["s"]);
    let result = f.parse();
    assert_eq!(result.unwrap_err().to_string(), "unknown flag: \"-x\"");
    assert_eq!(v0.get(), "");
    assert_eq!(f.args.len(), 1);
    assert_eq!(f.args.join(" "), "-x");
}
#[test]
fn case_no_argument() {
    let mut f = Flags::new(["prog", "-s"]);
    let v0 = f.string("", &["s"]);
    let result = f.parse();
    assert_eq!(result.unwrap_err().to_string(), "-s: needs an argument");
    assert_eq!(v0.get(), "");
    assert_eq!(f.args.len(), 1);
    assert_eq!(f.args.join(" "), "-s");
}
#[test]
fn case_multiple() {
    let mut f = Flags::new(["prog", "-s=a", "-s=b"]);
    let v0 = f.string("", &["s"]);
    let result = f.parse();
    assert_eq!(
        result.unwrap_err().to_string(),
        "flag given more than once: \"-s=b\""
    );
    assert_eq!(v0.get(), "a");
    assert_eq!(f.args.len(), 2);
    assert_eq!(f.args.join(" "), "-s=a -s=b");
}
#[test]
fn case_not_an_int() {
    let mut f = Flags::new(["prog", "-i=no"]);
    let v0 = f.int(42, &["i"]);
    let result = f.parse();
    assert_eq!(
        result.unwrap_err().to_string(),
        "-i=no: invalid syntax (must be a number)"
    );
    assert_eq!(v0.get(), 42);
    assert_eq!(f.args.len(), 1);
    assert_eq!(f.args.join(" "), "-i=no");
}
#[test]
fn case_not_an_int64() {
    let mut f = Flags::new(["prog", "-i=no"]);
    let v0 = f.int64(42, &["i"]);
    let result = f.parse();
    assert_eq!(
        result.unwrap_err().to_string(),
        "-i=no: invalid syntax (must be a number)"
    );
    assert_eq!(v0.get(), 42);
    assert_eq!(f.args.len(), 1);
    assert_eq!(f.args.join(" "), "-i=no");
}
#[test]
fn case_not_a_float() {
    let mut f = Flags::new(["prog", "-i=no"]);
    let v0 = f.float64(42.0, &["i"]);
    let result = f.parse();
    assert_eq!(
        result.unwrap_err().to_string(),
        "-i=no: invalid syntax (must be a number)"
    );
    assert_eq!(v0.get(), 42.000000);
    assert_eq!(f.args.len(), 1);
    assert_eq!(f.args.join(" "), "-i=no");
}
#[test]
fn case_s_arg() {
    let mut f = Flags::new(["prog", "-s=xx"]);
    let v0 = f.string("default", &["s"]);
    let result = f.parse();
    result.unwrap();
    assert_eq!(v0.get(), "xx");
    assert_eq!(f.args.len(), 0);
}
#[test]
fn case_s_arg_2() {
    let mut f = Flags::new(["prog", "--s=xx"]);
    let v0 = f.string("default", &["s"]);
    let result = f.parse();
    result.unwrap();
    assert_eq!(v0.get(), "xx");
    assert_eq!(f.args.len(), 0);
}
#[test]
fn case_s_arg_3() {
    let mut f = Flags::new(["prog", "--s=-xx"]);
    let v0 = f.string("default", &["s"]);
    let result = f.parse();
    result.unwrap();
    assert_eq!(v0.get(), "-xx");
    assert_eq!(f.args.len(), 0);
}
#[test]
fn case_s_o() {
    let mut f = Flags::new(["prog", "--s=-o"]);
    let v0 = f.string("default", &["s"]);
    let v1 = f.string("default", &["o"]);
    let result = f.parse();
    result.unwrap();
    assert_eq!(v0.get(), "-o");
    assert_eq!(v1.get(), "default");
    assert_eq!(f.args.len(), 0);
}
#[test]
fn case_s_o_2() {
    let mut f = Flags::new(["prog", "-s", "-o"]);
    let v0 = f.string("", &["s"]);
    let v1 = f.string("", &["o"]);
    let result = f.parse();
    assert_eq!(result.unwrap_err().to_string(), "-o: needs an argument");
    assert_eq!(v0.get(), "");
    assert_eq!(v1.get(), "");
    assert_eq!(f.args.len(), 2);
    assert_eq!(f.args.join(" "), "-s -o");
}
#[test]
fn case_s_arg_4() {
    let mut f = Flags::new(["prog", "--s", "xx"]);
    let v0 = f.string("default", &["s"]);
    let result = f.parse();
    result.unwrap();
    assert_eq!(v0.get(), "xx");
    assert_eq!(f.args.len(), 0);
}
#[test]
fn case_blank() {
    let mut f = Flags::new(["prog", "-s="]);
    let v0 = f.string("default", &["s"]);
    let result = f.parse();
    result.unwrap();
    assert_eq!(v0.get(), "");
    assert_eq!(f.args.len(), 0);
}
#[test]
fn case_blank_space() {
    let mut f = Flags::new(["prog", "-s", ""]);
    let v0 = f.string("default", &["s"]);
    let result = f.parse();
    result.unwrap();
    assert_eq!(v0.get(), "");
    assert_eq!(f.args.len(), 0);
}
#[test]
fn case_multiple_bool() {
    let mut f = Flags::new(["prog", "-b", "-b"]);
    let v0 = f.bool(false, &["b"]);
    let result = f.parse();
    result.unwrap();
    assert!(v0.get());
    assert_eq!(f.args.len(), 0);
}
#[test]
fn case_group_bool() {
    let mut f = Flags::new(["prog", "-a", "-b"]);
    let v0 = f.bool(false, &["a"]);
    let v1 = f.bool(false, &["b"]);
    let result = f.parse();
    result.unwrap();
    assert!(v0.get());
    assert!(v1.get());
    assert_eq!(f.args.len(), 0);
}
#[test]
fn case_group_bool_2() {
    let mut f = Flags::new(["prog", "-ab"]);
    let v0 = f.bool(false, &["a"]);
    let v1 = f.bool(false, &["b"]);
    let result = f.parse();
    result.unwrap();
    assert!(v0.get());
    assert!(v1.get());
    assert_eq!(f.args.len(), 0);
}
#[test]
fn case_group_bool_only_with_single() {
    let mut f = Flags::new(["prog", "--ab"]);
    let v0 = f.bool(false, &["a"]);
    let v1 = f.bool(false, &["b"]);
    let result = f.parse();
    assert_eq!(result.unwrap_err().to_string(), "unknown flag: \"--ab\"");
    assert!(!v0.get());
    assert!(!v1.get());
    assert_eq!(f.args.len(), 1);
    assert_eq!(f.args.join(" "), "--ab");
}
#[test]
fn case_long_flag_overrides_grouped_bool() {
    let mut f = Flags::new(["prog", "--ab", "x"]);
    let v0 = f.string("", &["ab"]);
    let v1 = f.bool(false, &["a"]);
    let v2 = f.bool(false, &["b"]);
    let result = f.parse();
    result.unwrap();
    assert_eq!(v0.get(), "x");
    assert!(!v1.get());
    assert!(!v2.get());
    assert_eq!(f.args.len(), 0);
}
#[test]
fn case_arguments_starting_with_work() {
    let mut f = Flags::new(["prog", "-b=-arg", "--long=--long"]);
    let v0 = f.string("", &["b"]);
    let v1 = f.string("", &["l", "long"]);
    let result = f.parse();
    result.unwrap();
    assert_eq!(v0.get(), "-arg");
    assert_eq!(v1.get(), "--long");
    assert_eq!(f.args.len(), 0);
}
#[test]
fn case_prefer_long() {
    let mut f = Flags::new(["prog", "-long"]);
    let v0 = f.bool(false, &["long"]);
    let v1 = f.bool(false, &["l"]);
    let v2 = f.bool(false, &["o"]);
    let v3 = f.bool(false, &["n"]);
    let v4 = f.bool(false, &["g"]);
    let result = f.parse();
    result.unwrap();
    assert!(v0.get());
    assert!(!v1.get());
    assert!(!v2.get());
    assert!(!v3.get());
    assert!(!v4.get());
    assert_eq!(f.args.len(), 0);
}
#[test]
fn case_prefer_long_2() {
    let mut f = Flags::new(["prog", "-long"]);
    let v0 = f.bool(false, &["l"]);
    let v1 = f.bool(false, &["o"]);
    let v2 = f.bool(false, &["long"]);
    let v3 = f.bool(false, &["n"]);
    let v4 = f.bool(false, &["g"]);
    let result = f.parse();
    result.unwrap();
    assert!(!v0.get());
    assert!(!v1.get());
    assert!(v2.get());
    assert!(!v3.get());
    assert!(!v4.get());
    assert_eq!(f.args.len(), 0);
}
#[test]
fn case_optional() {
    let mut f = Flags::new(["prog", "-s1", "-s2", "val"]);
    let v0 = f.optional().string("def1", &["s1"]);
    let v1 = f.string("def2", &["s2"]);
    let result = f.parse();
    result.unwrap();
    assert_eq!(v0.get(), "def1");
    assert_eq!(v1.get(), "val");
    assert_eq!(f.args.len(), 0);
}
#[test]
fn case_optional_at_end() {
    let mut f = Flags::new(["prog", "-s2", "val", "-s1"]);
    let v0 = f.optional().string("def1", &["s1"]);
    let v1 = f.string("def2", &["s2"]);
    let result = f.parse();
    result.unwrap();
    assert_eq!(v0.get(), "def1");
    assert_eq!(v1.get(), "val");
    assert_eq!(f.args.len(), 0);
}
#[test]
fn case_optional_works_for_one_flag_only() {
    let mut f = Flags::new(["prog", "-s1", "-s2"]);
    let v0 = f.optional().string("def1", &["s1"]);
    let v1 = f.string("def2", &["s2"]);
    let result = f.parse();
    assert_eq!(result.unwrap_err().to_string(), "-s2: needs an argument");
    assert_eq!(v0.get(), "def1");
    assert_eq!(v1.get(), "def2");
    assert_eq!(f.args.len(), 2);
    assert_eq!(f.args.join(" "), "-s1 -s2");
}
#[test]
fn case_optional_int() {
    let mut f = Flags::new(["prog", "-i1", "-s2", "val", "-i2", "2"]);
    let v0 = f.optional().int(11, &["i1"]);
    let v1 = f.optional().int(12, &["i2"]);
    let v2 = f.string("def2", &["s2"]);
    let result = f.parse();
    result.unwrap();
    assert_eq!(v0.get(), 11);
    assert_eq!(v1.get(), 2);
    assert_eq!(v2.get(), "val");
    assert_eq!(f.args.len(), 0);
}
#[test]
fn case_optional_int_at_end() {
    let mut f = Flags::new(["prog", "-i1", "-s2", "val", "-i2"]);
    let v0 = f.optional().int(11, &["i1"]);
    let v1 = f.optional().int(12, &["i2"]);
    let v2 = f.string("def2", &["s2"]);
    let result = f.parse();
    result.unwrap();
    assert_eq!(v0.get(), 11);
    assert_eq!(v1.get(), 12);
    assert_eq!(v2.get(), "val");
    assert_eq!(f.args.len(), 0);
}
#[test]
fn case_leading() {
    let mut f = Flags::new(["", "-b"]);
    let v0 = f.bool(false, &["-b"]);
    let result = f.parse();
    result.unwrap();
    assert!(v0.get());
    assert_eq!(f.args.len(), 0);
}
#[test]
fn case_leading_2() {
    let mut f = Flags::new(["", "-b"]);
    let v0 = f.bool(false, &["--b", "--bool"]);
    let result = f.parse();
    result.unwrap();
    assert!(v0.get());
    assert_eq!(f.args.len(), 0);
}
#[test]
fn case_leading_3() {
    let mut f = Flags::new(["", "-bool"]);
    let v0 = f.bool(false, &["--a", "--bool"]);
    let result = f.parse();
    result.unwrap();
    assert!(v0.get());
    assert_eq!(f.args.len(), 0);
}
#[test]
fn case_short_without_space() {
    let mut f = Flags::new(["prog", "-w8"]);
    let v0 = f.int(0, &["w"]);
    let result = f.parse();
    result.unwrap();
    assert_eq!(v0.get(), 8);
    assert_eq!(f.args.len(), 0);
}
#[test]
fn case_short_without_space_2() {
    let mut f = Flags::new(["prog", "-bw8", "X"]);
    let v0 = f.bool(false, &["b"]);
    let v1 = f.int(0, &["w"]);
    let result = f.parse();
    result.unwrap();
    assert!(v0.get());
    assert_eq!(v1.get(), 8);
    assert_eq!(f.args.len(), 1);
    assert_eq!(f.args.join(" "), "X");
}
#[test]
fn case_short_without_space_3() {
    let mut f = Flags::new(["prog", "-w", "81"]);
    let v0 = f.bool(false, &["b"]);
    let v1 = f.int(0, &["w"]);
    let result = f.parse();
    result.unwrap();
    assert!(!v0.get());
    assert_eq!(v1.get(), 81);
    assert_eq!(f.args.len(), 0);
}
#[test]
fn case_short_without_space_4() {
    let mut f = Flags::new(["prog", "-bw81", "X"]);
    let v0 = f.bool(false, &["b"]);
    let v1 = f.int(0, &["w"]);
    let result = f.parse();
    result.unwrap();
    assert!(v0.get());
    assert_eq!(v1.get(), 81);
    assert_eq!(f.args.len(), 1);
    assert_eq!(f.args.join(" "), "X");
}
#[test]
fn case_short_without_space_5() {
    let mut f = Flags::new(["prog", "-w81"]);
    let v0 = f.bool(false, &["1"]);
    let v1 = f.int(0, &["w"]);
    let result = f.parse();
    result.unwrap();
    assert!(!v0.get());
    assert_eq!(v1.get(), 81);
    assert_eq!(f.args.len(), 0);
}
#[test]
fn case_short_without_space_6() {
    let mut f = Flags::new(["prog", "-w18"]);
    let v0 = f.bool(false, &["1"]);
    let v1 = f.int(0, &["w"]);
    let result = f.parse();
    result.unwrap();
    assert!(!v0.get());
    assert_eq!(v1.get(), 18);
    assert_eq!(f.args.len(), 0);
}
#[test]
fn case_short_without_space_7() {
    let mut f = Flags::new(["prog", "-w8"]);
    let v0 = f.bool(false, &["w"]);
    let result = f.parse();
    assert_eq!(result.unwrap_err().to_string(), "unknown flag: \"-w8\"");
    assert!(!v0.get());
    assert_eq!(f.args.len(), 1);
    assert_eq!(f.args.join(" "), "-w8");
}
#[test]
fn case_multiple_flags_opt_multiple() {
    let mut f = Flags::new(["prog", "-w10"]);
    let v0 = f.int(0, &["w"]);
    let result = f.parse_with(ParseOptions {
        allow_multiple: true,
        ..Default::default()
    });
    result.unwrap();
    assert_eq!(v0.get(), 10);
    assert_eq!(f.args.len(), 0);
}
#[test]
fn case_multiple_flags_opt_multiple_2() {
    let mut f = Flags::new(["prog", "-w10", "-w20"]);
    let v0 = f.int(0, &["w"]);
    let result = f.parse_with(ParseOptions {
        allow_multiple: true,
        ..Default::default()
    });
    result.unwrap();
    assert_eq!(v0.get(), 20);
    assert_eq!(f.args.len(), 0);
}
#[test]
fn case_multiple_flags_opt_multiple_3() {
    let mut f = Flags::new(["prog", "-w10", "-w20"]);
    let v0 = f.optional().int(0, &["w"]);
    let result = f.parse_with(ParseOptions {
        allow_multiple: true,
        ..Default::default()
    });
    result.unwrap();
    assert_eq!(v0.get(), 20);
    assert_eq!(f.args.len(), 0);
}
#[test]
fn case_multiple_flags_opt_multiple_4() {
    let mut f = Flags::new(["prog", "-w10", "-w"]);
    let v0 = f.optional().int(0, &["w"]);
    let result = f.parse_with(ParseOptions {
        allow_multiple: true,
        ..Default::default()
    });
    result.unwrap();
    assert_eq!(v0.get(), 10);
    assert_eq!(f.args.len(), 0);
}
#[test]
fn case_and_are_identical() {
    let mut f = Flags::new(["prog", "-st-r", "a", "-st_r=b", "-cn-t", "-cn_t", "-boo_l"]);
    let v0 = f.string_list(vec![], &["st-r"]);
    let v1 = f.int_counter(0, &["cn-t"]);
    let v2 = f.bool(false, &["boo-l"]);
    let result = f.parse();
    result.unwrap();
    assert_eq!(v0.get(), ["a", "b"]);
    assert_eq!(v1.get(), 2);
    assert!(v2.get());
    assert_eq!(f.args.len(), 0);
}
#[test]
fn case_and_are_identical_2() {
    let mut f = Flags::new(["prog", "-st-r", "a", "-st_r=b", "-cn-t", "-cn_t", "-boo-l"]);
    let v0 = f.string_list(vec![], &["st_r"]);
    let v1 = f.int_counter(0, &["cn_t"]);
    let v2 = f.bool(false, &["boo_l"]);
    let result = f.parse();
    result.unwrap();
    assert_eq!(v0.get(), ["a", "b"]);
    assert_eq!(v1.get(), 2);
    assert!(v2.get());
    assert_eq!(f.args.len(), 0);
}
