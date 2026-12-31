//! Tells development builds which commit they are built from.

use std::process::Command;

/// What the apps are built from. Cargo runs this script in the package's folder.
const SOURCES: [&str; 3] = ["../../packages", "../../Cargo.toml", "../../Cargo.lock"];

fn main() {
    for source in SOURCES {
        println!("cargo:rerun-if-changed={source}");
    }
    // Git adds a line to this whenever the checked-out commit changes, even if no file does.
    if let Some(log) = git(&["rev-parse", "--git-path", "logs/HEAD"]) {
        println!("cargo:rerun-if-changed={log}");
    }

    let commit = built_from().unwrap_or_else(|| "unknown commit".to_owned());
    println!("cargo:rustc-env=BUILT_FROM={commit}");
}

/// The commit, and whether anything was edited since.
fn built_from() -> Option<String> {
    let commit = git(&["rev-parse", "--short=7", "HEAD"])?;
    let status = ["--no-optional-locks", "status", "--porcelain", "--"];
    let edits = git(&[&status[..], &SOURCES[..]].concat())?;
    Some(if edits.is_empty() {
        commit
    } else {
        format!("{commit}, edited")
    })
}

/// What a Git command prints, or nothing if it fails, such as outside a repository.
fn git(arguments: &[&str]) -> Option<String> {
    let output = Command::new("git").args(arguments).output().ok()?;
    let printed = String::from_utf8(output.stdout).ok()?;
    output.status.success().then(|| printed.trim().to_owned())
}
