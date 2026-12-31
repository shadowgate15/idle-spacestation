//! Measuring another version of the game.
//!
//! This simulator is built against that version's rules, so that both are played and measured in the
//! same way. When its players can't play that version, such as when they have learned to do something
//! it didn't have, the simulator that came with that version plays it instead.

use std::{error::Error, fs, path::Path, process::Command};

use simulator::Report;

const REPO: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
const WORKSPACE: &str = "\
[workspace]
resolver = \"2\"
members = [\"packages/game\", \"packages/simulator\"]
";

/// Measures the game as it was at a commit, or at anything else that Git can resolve to one.
pub fn measure_commit(revision: &str) -> Result<Report, Box<dyn Error>> {
    let commit = output(Command::new("git").current_dir(REPO).args([
        "rev-parse",
        "--verify",
        "--end-of-options",
        &format!("{revision}^{{commit}}"),
    ]))?;
    let commit = commit.trim();
    let builds = Path::new(REPO).join("target/simulator");
    let workspace = builds.join(commit);
    eprintln!("Building and playing {revision}...");

    // Start afresh, because the simulator may have changed since the last time.
    if workspace.exists() {
        fs::remove_dir_all(&workspace)?;
    }
    unpack(commit, "packages/game", &workspace)?;
    fs::write(workspace.join("Cargo.toml"), WORKSPACE)?;
    let simulator = workspace.join("packages/simulator");
    fs::create_dir_all(simulator.join("src"))?;
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    fs::copy(here.join("Cargo.toml"), simulator.join("Cargo.toml"))?;
    for file in fs::read_dir(here.join("src"))? {
        let file = file?;
        fs::copy(file.path(), simulator.join("src").join(file.file_name()))?;
    }
    let build = builds.join("build");
    let error = match run(&workspace, &build) {
        Ok(report) => return Ok(report),
        Err(error) => error,
    };

    fs::remove_dir_all(&simulator)?;
    if unpack(commit, "packages/simulator", &workspace).is_err() {
        return Err(format!(
            "{error}\nThe simulated players can't play {revision}, and it has none of its own."
        )
        .into());
    }
    eprintln!("These players can't play {revision}, so the ones that came with it are playing it.");
    run(&workspace, &build)
}

/// Puts one folder from a commit, and its `Cargo.lock`, into a workspace.
fn unpack(commit: &str, folder: &str, workspace: &Path) -> Result<(), Box<dyn Error>> {
    fs::create_dir_all(workspace)?;
    let archive = workspace.join("archive.tar");
    output(
        Command::new("git")
            .current_dir(REPO)
            .args(["archive", "--output"])
            .arg(&archive)
            .args([commit, folder, "Cargo.lock"]),
    )?;
    // The files count as changed just now (`-m`), not when they were committed. Otherwise Cargo would
    // reuse what it built from another commit after that.
    output(
        Command::new("tar")
            .current_dir(workspace)
            .args(["-xmf", "archive.tar"]),
    )?;
    Ok(())
}

fn run(workspace: &Path, build: &Path) -> Result<Report, Box<dyn Error>> {
    let report = output(
        Command::new("cargo")
            .current_dir(workspace)
            .env("CARGO_TARGET_DIR", build)
            .args([
                "run",
                "--quiet",
                "--release",
                "-p",
                "simulator",
                "--",
                "json",
            ]),
    )?;
    Ok(serde_json::from_str(&report)?)
}

/// What a command printed, or what it complained of if it failed.
fn output(command: &mut Command) -> Result<String, Box<dyn Error>> {
    let output = command.output()?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into());
    }
    Ok(String::from_utf8(output.stdout)?)
}
