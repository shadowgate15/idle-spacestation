# Game

The station's state and every rule, in plain Rust with no Dioxus or platform dependency. It never reads the clock, storage or a source of randomness: callers pass in what it needs.

- **Interface**: create a `Station`, `apply` an `Action` (or `check` whether it's allowed), `advance` it by the time that has passed and read its `view`. `take_events` reports what has happened since it was last called, once. A refused action changes nothing and returns a `Refusal`.
- **Time**: `advance` runs in fixed steps and carries the remainder. What changes over time happens in `step`, in `src/time.rs`. A long time is cut short once every step would only add the same Materials, or do as much work on a stage, so nothing in a step may depend on the size of the stockpile, on how far a stage has come or on what `Run` has recorded. `advance_through_absence` does the same as `advance`, and also reports what the player missed.
- **Saving**: `save` writes every field of `Station` as versioned text, except events not reported yet, `save_at` adds the time so that `saved_at` can tell how long ago that was, and `load` refuses text it can't read or a station that couldn't exist. An older save is first brought up to date, one version at a time, and a newer one is reported as such. `src/save.rs` holds the versions and the checks. Read [Changing what is saved](#changing-what-is-saved) before changing either.
- **What follows a change**: whatever changes the station tells `follow_up`, in `src/follow_up.rs`, what happened. That is the one place that decides which hints, offers and crew placement follow, and in which order, so a new hint or offer goes there. `tests/follow_ups.rs` checks the order.
- **Voice**: `src/headline.rs`, `src/log.rs`, `src/absence.rs` and `src/launch.rs` hold everything the station says about itself, and `src/shortage.rs` decides when a shortage is worth remarking on. The log stores events, each with one line that moves to the top when it happens again.
- **Tuning**: every starting value, cost, rate and threshold is in `src/tuning.rs`.
- **Rules**: each part of the station (`reactor`, `cooling`, `power`, `crew`, `materials`, `service`, `efficiency`, `balance`, `upgrade`, `automation`, `construction`, `launch`, `name`) has its own module, holding its rules as an `impl Station` block and its part of the `View`.
- **Tests**: `tests/` plays the game through the public interface only, using the helpers in `tests/common`. They check relationships rather than exact costs or rates, so they survive retuning.

## Changing what is saved

Every version opens the saves of all earlier ones, from version 5 on. This is a promise to players from the first build given to anyone besides the owner, the web demo included. Until then a change may break it, but only if the owner agrees.

A build that meets a save of its own version that it can't make sense of calls it damaged and starts over, keeping only a copy the player can't open. One that meets a higher version leaves the save alone and asks for an update. So a new version is needed whenever the build before could refuse a new save, not only when this one could refuse an old save:

- **A field or a name changes**: one is added, removed or renamed in `Station` or any type inside it, such as a new `Service` or `Event`. `src/save.rs` tests this.
- **A value means something else or is written another way**, such as another unit.
- **More becomes possible**: a limit that `is_possible` checks is loosened, including by retuning, such as a higher reactor capacity or more crew needed at a level. No test notices this.

While a version hasn't left your branch, change it freely. Once it is on `main`, make a new one:

1. Add a step to the end of `STEPS` in `src/save.rs`, which also raises the version. It changes the saved JSON from the last version's form to the new one, and fills in new fields there rather than with `#[serde(default)]`. If old saves are fine as they are, it only returns `Some(())`. A step stays as it was written, so give it its own copy of any number it needs from `tuning`.
2. Add `tests/saves/version_<N>/format.txt`, with what the failing test prints.
3. Add sample saves beside it, written by the game itself: a young station, and one that has whatever is new. In `tests/saving.rs`, check that each is resumed as it was left.
4. Leave the older versions' folders as they are. If their tests fail, fix the step or the limits. When retuning makes an old station impossible, bring it within the new limits as it is loaded, as is done for `next_arrival_in`.

`version` and `saved_at` stay where they are in every version, because they are read before any step is taken.
