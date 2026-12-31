//! The command for measuring how the game paces. See `README.md`.

mod compare;

use std::{env, error::Error, fs, process::ExitCode};

use simulator::{comparison, match_save, measure, summary, PERIODS};

const USAGE: &str = "\
Plays the game with simulated players and measures how each game went.

Usage: cargo run --release -p simulator -- [COMMAND]

  (none)                      Measure the game as it is in this checkout
  compare <BEFORE> [<AFTER>]  Compare two commits, or a commit with this checkout
  match <SAVE>                Set the station in a save beside the simulated players'
  json [<COMMIT>]             Measure one version, with every value and the growth curves";

fn main() -> ExitCode {
    match run() {
        Ok(output) => {
            println!("{output}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<String, Box<dyn Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let here = || measure(PERIODS.len());
    Ok(match args[..] {
        [] => summary(&here()),
        ["compare", before] => comparison(&compare::measure_commit(before)?, &here()),
        ["compare", before, after] => comparison(
            &compare::measure_commit(before)?,
            &compare::measure_commit(after)?,
        ),
        ["match", save] => match_save(&fs::read_to_string(save)?)?,
        ["json", commit] => serde_json::to_string_pretty(&compare::measure_commit(commit)?)?,
        ["json"] => serde_json::to_string_pretty(&here())?,
        ["help" | "--help" | "-h"] => USAGE.to_owned(),
        _ => return Err(USAGE.into()),
    })
}
