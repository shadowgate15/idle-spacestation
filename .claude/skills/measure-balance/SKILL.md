---
name: measure-balance
description: Measure the game's pacing and balance with simulated players. Use when a change touches costs, rates, rules or what the player can do, when asked how the game paces or balances, or when a playtest leaves a save.
---

# Measure balance

`packages/simulator` plays the game and prints a report. Its `README.md` defines the players and every measure; read it before interpreting one.

## Changing the game

1. **Teach the players.** If the player can now do something new, the simulated players must do it in the same pull request, when a sensible person would. Add its clicks and any milestone. Done when `cargo test -p simulator` passes and the planner uses the new thing in a real game.
2. **Compare** with where the branch started: `cargo run --release -p simulator -- compare "$(git merge-base origin/main HEAD)"`. If the players can no longer play the old version, report this version alone and say so.
3. **Explain** every row that moved noticeably, in either direction. A surprising row is as often a player who misunderstands the game as a problem with the game, so find out which before believing it.
4. **Report** in the pull request's Evidence section: one or two sentences on what got better or worse for someone playing, then the rows that moved, with the full output in a `<details>` block. Add a chart from the `json` command's growth curves when the shape over time is the point.

The report informs; Taylor's playtest decides. Turn a finding into a test in `packages/game` only once a playtest has confirmed that it matters.

## Reading a report

- **Choice comes first**: more time with two or more sensible purchases, and shorter waits, are better. One part being the only sensible purchase most of the time is what a playtest felt as "one upgrade always wins".
- **Materials made is background.** More isn't better.
- **Agreement matters.** Trust a change that holds for the planner, the eager player and the check-in player over one that only the planner sees.
- **Fun and clarity can't be measured here.** Say so when the question is about them, and suggest what to playtest.

## One-off questions

For "what if", change the values in `packages/game/src/tuning.rs`, compare with `HEAD`, and put them back. For anything the report doesn't measure, write a throwaway program in `packages/simulator/examples/` that uses `play` and reads its looks, then delete it. If the same question comes up again, make it a measure.

## After a playtest

Ask for the save. Run the `match` command on it to set the playtest's station beside the simulated players' at the same number of upgrades. If they grew very different parts, find out why, and correct the players if they are playing in a way a person wouldn't.
