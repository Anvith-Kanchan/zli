use crate::program;
use std::io::{self, Write};
pub fn version() -> &'static str {
    env!("ZLI_BUILD_VERSION")
}
pub fn write_version(mut out: impl Write, verbose: bool) -> io::Result<()> {
    let name = option_env!("ZLI_PROGNAME")
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(program);
    writeln!(
        out,
        "{name} {}; {} {}/{}; profile={}",
        version(),
        env!("ZLI_RUSTC"),
        std::env::consts::OS,
        std::env::consts::ARCH,
        env!("ZLI_PROFILE")
    )?;
    if verbose {
        writeln!(
            out,
            "\npackage: {} {}\ntarget: {}\nhost: {}\noptimization: {}\nprofiling: {}",
            env!("CARGO_PKG_NAME"),
            env!("CARGO_PKG_VERSION"),
            env!("ZLI_TARGET"),
            env!("ZLI_HOST"),
            env!("ZLI_OPT_LEVEL"),
            cfg!(feature = "profiling")
        )?;
    }
    Ok(())
}
pub fn print_version(verbose: bool) -> io::Result<()> {
    write_version(io::stdout().lock(), verbose)
}
