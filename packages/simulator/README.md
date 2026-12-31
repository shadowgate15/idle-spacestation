# Simulator

Plays the game with simulated players and measures how each game feels to play. It informs how the game is tuned and never fails a build: a playtest has the final say. It isn't part of any app.

```bash
cargo run --release -p simulator                    # this checkout
cargo run --release -p simulator -- compare main    # a commit against this checkout, uncommitted changes included
cargo run --release -p simulator -- help            # everything else
```

A report takes about a minute and a half on four cores, and a comparison under four. The same version of the game always gives the same report.

## Players

They do only what the screen offers. All but the careless one place crew well, buy at most one upgrade at each look, trim power that understaffed services can't use, and buy automation once it costs no more than fabrication's next upgrade. To judge an upgrade they try it on a copy of the station, given endless Materials by editing its save. Once construction is offered they bring it online, start its stages and launch the new station as soon as it is ready. A stage gets the crew and power that the other services leave, and whichever of the two it has least of is made up for first.

- **Planner**: looks every 5 seconds and saves for whatever pays for itself soonest, counting everything that has to grow with it. While there is a new station to build, they save for its next stage together with what that stage needs, and buy other upgrades only when those don't delay paying for the rest of the build.
- **Eager**: looks every 5 seconds and buys the first sensible upgrade they can afford. They judge what is sensible as well as the planner does, but never save, except for a stage: once one can be started, they buy nothing else until it is. While it is under way, what it needs comes first.
- **Check-in**: the planner, but there for only 10 minutes at hours 0, 5, 10 and 15 of each day. The game is closed in between, so the station grows by what it does during an absence.
- **Careless**: 20 games of doing anything at any time, most with a favorite part to upgrade. They rarely grow large enough to be offered construction, but try it if they do. At the end of each period a planner takes over, to see how long recovery takes.

## Measures

Each covers a period that starts when the station wakes, such as its first 4 hours. Waits and choices count only while the player is there.

- **Sensible purchase**: an upgrade that raises the settled Materials rate by over 1%, or that belongs to the cheapest set found that lets fabrication's next upgrade run fully, or that the stage under way needs to run fully. The next stage counts as one too while it waits to be started. When a set has several, each counts, since the player chooses the order. It counts whether or not it is affordable. "Settled" means everyone there is room for has arrived and is well placed.
- **Longest wait**: how long nothing sensible was affordable. Buying something or starting a stage starts a new wait.
- **Bottleneck**: the part that has to grow before fabrication can, or fabrication itself. It moved often even in the version whose playtest found that fabrication always won, so read it together with the time with only one sensible purchase.
- **Doubling and stall**: measured from the highest rate so far, so recovering from a dip isn't growth. Expect a long stall during a build, when Materials go into the stages and what they need instead of into fabrication. "Over" means it was still going on at the end of the period. For the check-in player they include time away.
- **Clicks**: presses of the crew buttons and changes of a power limit.
- **Milestones**: a stage counts once it is finished, and construction once it is online.
- **Recovery**: until every service but construction is online and running fully, with the planner playing as usual.

## Where things are

- `src/prospects.rs`: what an upgrade would lead to, found by trying it on a copy of the station.
- `src/player.rs`: the players.
- `src/measures.rs` and `src/report.rs`: what is measured, and over which periods.
- `src/compare.rs`: builds this simulator against another commit's `packages/game`. When these players can't play that version, the simulator that came with it plays instead, and it says so. Differences between the players then count as differences between the games.
