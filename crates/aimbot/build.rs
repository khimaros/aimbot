// embed the exact git tag (without leading 'v') as AIMBOT_VERSION when built on
// a tagged commit, falling back to CARGO_PKG_VERSION. local and ci builds on
// the same tag produce identical --version output without ci-only env vars.
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-env-changed=AIMBOT_VERSION");
    if let Ok(git_dir) = git_output(&["rev-parse", "--git-dir"]) {
        println!("cargo:rerun-if-changed={git_dir}/HEAD");
        println!("cargo:rerun-if-changed={git_dir}/packed-refs");
        println!("cargo:rerun-if-changed={git_dir}/refs/tags");
    }
    let version = std::env::var("AIMBOT_VERSION")
        .ok()
        .filter(|v| !v.is_empty())
        .or_else(|| git_output(&["describe", "--tags", "--exact-match"]).ok())
        .map(|v| v.strip_prefix('v').unwrap_or(&v).to_string())
        .unwrap_or_else(|| std::env::var("CARGO_PKG_VERSION").unwrap_or_default());
    println!("cargo:rustc-env=AIMBOT_VERSION={version}");
}

fn git_output(args: &[&str]) -> Result<String, ()> {
    let out = Command::new("git").args(args).output().map_err(|_| ())?;
    if !out.status.success() {
        return Err(());
    }
    let s = String::from_utf8(out.stdout).map_err(|_| ())?;
    let trimmed = s.trim();
    if trimmed.is_empty() {
        return Err(());
    }
    Ok(trimmed.to_string())
}
