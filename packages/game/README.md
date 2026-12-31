# Game

The station's state and every rule, in plain Rust with no Dioxus or platform dependency. It never reads the clock, storage or a source of randomness: callers pass in what it needs.

- **Interface**: create a `Station`, `apply` an `Action` (or `check` whether it's allowed), `advance` it by the time that has passed and read its `view`. `take_events` reports what has happened since it was last called, once. A refused action changes nothing and returns a `Refusal`.
- **Time**: `advance` runs in fixed steps and carries the remainder. What changes over time happens in `step`, in `src/time.rs`. A long time is cut short once every step would only add the same Materials, or do as much work on a stage, so nothing in a step may depend on the size of the stockpile, on how far a stage has come or on what `Run` has recorded. `advance_through_absence` does the same as `advance`, and also reports what the player missed.
- **Saving**: `save` writes every field of `Station` as versioned text, except events not reported yet, `save_at` adds the time so that `saved_at` can tell how long ago that was, and `load` refuses text it can't read or a station that couldn't exist. `src/save.rs` holds the version and the checks. When a change stops earlier saves from loading, `tests/saving.rs` fails and says what to do.
- **Voice**: `src/headline.rs`, `src/log.rs`, `src/absence.rs` and `src/launch.rs` hold everything the station says about itself, and `src/shortage.rs` decides when a shortage is worth remarking on. The log stores events, each with one line that moves to the top when it happens again.
- **Tuning**: every starting value, cost, rate and threshold is in `src/tuning.rs`.
- **Rules**: each part of the station (`reactor`, `cooling`, `power`, `crew`, `materials`, `service`, `efficiency`, `balance`, `upgrade`, `automation`, `construction`, `launch`, `name`) has its own module, holding its rules as an `impl Station` block and its part of the `View`.
- **Tests**: `tests/` plays the game through the public interface only, using the helpers in `tests/common`. They check relationships rather than exact costs or rates, so they survive retuning.
