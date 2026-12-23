//! Show the full palette, a true-color sample, or a brightness ramp.
use zli::*;
fn chart(bg: bool) {
    let show = |c: Color| if bg { c.bg() } else { c };
    for (i, (name, c)) in [
        ("Bold", BOLD),
        ("Dim", DIM),
        ("Italic", ITALIC),
        ("Underline", UNDERLINE),
        ("Undercurl", UNDERCURL),
        ("Overline", OVERLINE),
        ("Reverse", REVERSE),
        ("Concealed", CONCEALED),
        ("StrikeOut", STRIKE_OUT),
    ]
    .iter()
    .enumerate()
    {
        if i == 5 {
            println!()
        }
        print!("{name:10}{} ", c.paint(&format!("{0}{0}", i + 1), true))
    }
    print!("\nStandard colors:       ");
    let palette = [BLACK, RED, GREEN, YELLOW, BLUE, MAGENTA, CYAN, WHITE];
    for i in 0..16 {
        let c = palette[i % 8].brighten((i / 8) as i32);
        print!("{}", show(c).paint(&format!("{i:<3}"), true))
    }
    print!("\nStandard colors (256): ");
    for i in 0..16 {
        print!("{}", show(color256(i)).paint(&format!("{i:<3}"), true))
    }
    println!();
    for half in 0..2 {
        for row in 0..6 {
            let start = 16 + row * 36 + half * 18;
            println!();
            for i in start..start + 18 {
                print!("{}", show(color256(i)).paint(&format!("{i:<4}"), true))
            }
        }
    }
    print!("\nGrey-tones: ");
    for i in 232..=255 {
        if i == 244 {
            print!("\n            ")
        }
        print!("{}", show(color256(i)).paint(&format!("{i:<4}"), true))
    }
    println!(
        "\nUse '{} bg' for backgrounds, 'brighten COLOR' for a ramp, or '#RGB' for a sample.",
        program()
    );
}
fn name(c: Color) -> String {
    let v = c.0 >> COLOR_OFFSET_BG;
    if c.0 & color256(0).bg().0 != 0 {
        format!("{v}")
    } else {
        format!("#{:02x}{:02x}{:02x}", v & 255, (v >> 8) & 255, v >> 16)
    }
}
fn ramp(c: Color, step: i32) {
    let width = terminal_size(std::io::stdout())
        .map_or(76, |size| size.0)
        .saturating_sub(12)
        .max(1);
    let mut last = c;
    print!("{:10}", if step > 0 { "Brighten:" } else { "Darken:" });
    for i in 0..=256 {
        let next = c.brighten(i * step);
        if i > 0 && last == next {
            println!(
                "{}\n          {} → {} in {} steps",
                RESET.escape(true),
                name(c),
                name(last),
                i - 1
            );
            break;
        }
        if i > 0 && i % i32::from(width) == 0 {
            print!("{}\n          ", RESET.escape(true))
        }
        print!("{} ", next.escape(true));
        last = next;
    }
}
fn parse(s: &str) -> Color {
    if s.starts_with('#') {
        let c = color_hex(s);
        if c == COLOR_ERROR {
            fatalf("invalid RGB color")
        }
        c
    } else {
        color256(f(s.parse()))
    }
}
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [] => chart(false),
        [cmd] if cmd == "bg" => chart(true),
        [cmd, s] if cmd == "brighten" => {
            let c = parse(s).bg();
            ramp(c, 1);
            ramp(c, -1)
        }
        [s] if s.starts_with('#') => {
            let c = parse(s);
            println!(
                "Foreground: {}\nBackground: {}",
                c.paint("XXX", true),
                c.bg().paint("XXX", true)
            )
        }
        _ => fatalf("usage: colortest [bg | brighten COLOR | '#RGB']"),
    }
}
