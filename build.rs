use std::{env, process::Command};

fn run(program: &str, args: &[&str]) -> Option<String> {
    let result = Command::new(program).args(args).output().ok()?;
    result
        .status
        .success()
        .then(|| String::from_utf8_lossy(&result.stdout).trim().to_owned())
}
fn git(args: &[&str]) -> Option<String> {
    run("git", args)
}
fn revision() -> Option<String> {
    // A vendored dependency must not report its containing workspace's revision.
    if !std::path::Path::new(".git").exists() {
        return None;
    }
    for path in [
        ".git/HEAD",
        ".git/index",
        ".git/refs",
        "src",
        "Cargo.toml",
        "Cargo.lock",
        "build.rs",
        "tests",
        "README.md",
        "flag.md",
    ] {
        println!("cargo:rerun-if-changed={path}");
    }
    let mut version = git(&["describe", "--tags", "--exact-match", "HEAD"]).or_else(|| {
        let hash = git(&["rev-parse", "HEAD"])?;
        let date = git(&["log", "-1", "--format=%cs"])?;
        Some(format!("{}/{date}", hash.get(..8)?))
    })?;
    if !git(&["status", "--porcelain", "--untracked-files=no"])?.is_empty() {
        version.push_str(" (modified)")
    }
    Some(version)
}
fn main() {
    for key in ["ZLI_VERSION", "ZLI_PROGNAME"] {
        println!("cargo:rerun-if-env-changed={key}")
    }
    let version = env::var("ZLI_VERSION")
        .ok()
        .filter(|s| !s.is_empty())
        .or_else(revision)
        .unwrap_or_else(|| format!("v{}", env!("CARGO_PKG_VERSION")));
    println!("cargo:rustc-env=ZLI_BUILD_VERSION={version}");
    let compiler = run(&env::var("RUSTC").unwrap(), &["--version"]).unwrap_or_default();
    println!("cargo:rustc-env=ZLI_RUSTC={compiler}");
    for key in ["PROFILE", "TARGET", "HOST", "OPT_LEVEL"] {
        println!("cargo:rustc-env=ZLI_{key}={}", env::var(key).unwrap())
    }
}
