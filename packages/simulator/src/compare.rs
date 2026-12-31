//! Measuring another version of the game, by building this simulator against that version's rules.

use std::{
    error::Error,
    fs,
    path::Path,
    process::{Command, Stdio},
};

use simulator::Report;

/// Compiled in, so that both versions are measured in the same way.
const REPO: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
const WORKSPACE: &str = "\
[workspace]
resolver = \"2\"
members = [\"packages/game\", \"packages/simulator\"]
";

/// Measures the game as it was at a commit, or anything else that Git can resolve to one.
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
    fs::create_dir_all(&workspace)?;
    let archive = workspace.join("game.tar");
    output(
        Command::new("git")
            .current_dir(REPO)
            .args(["archive", "--output"])
            .arg(&archive)
            .args([commit, "packages/game", "Cargo.lock"]),
    )?;
    output(
        Command::new("tar")
            .current_dir(&workspace)
            .args(["-xf", "game.tar"]),
    )?;
    fs::write(workspace.join("Cargo.toml"), WORKSPACE)?;
    let simulator = workspace.join("packages/simulator");
    fs::create_dir_all(simulator.join("src"))?;
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    fs::copy(here.join("Cargo.toml"), simulator.join("Cargo.toml"))?;
    for file in fs::read_dir(here.join("src"))? {
        let file = file?;
        fs::copy(file.path(), simulator.join("src").join(file.file_name()))?;
    }

    let report = output(
        Command::new("cargo")
            .current_dir(&workspace)
            .env("CARGO_TARGET_DIR", builds.join("build"))
            .args([
                "run",
                "--quiet",
                "--release",
                "-p",
                "simulator",
                "--",
                "json",
            ]),
    )
    .map_err(|error| format!("The simulated players can't play {revision}.\n{error}"))?;
    Ok(serde_json::from_str(&report)?)
}

/// What a command printed, or an error if it failed. Its own messages go straight to the screen.
fn output(command: &mut Command) -> Result<String, Box<dyn Error>> {
    let output = command.stderr(Stdio::inherit()).output()?;
    if !output.status.success() {
        return Err(format!("{command:?} failed").into());
    }
    Ok(String::from_utf8(output.stdout)?)
}
