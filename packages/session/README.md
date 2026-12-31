# Session

One sitting of play, from opening the game to closing it: resuming the station, keeping it up to date, saving it, noticing that another copy of the game has taken over, starting over, and what to tell the player about their save. It is plain Rust that depends on [`game`](../game), not on Dioxus, and it builds for the browser too.

- **Interface**: `Session::open` resumes the station or starts a new one, and takes the save. Then `apply` the player's actions, call `catch_up` often, and read `view`, `absence` and `notice`. `start_over` replaces the station and its save. The order in which any of this has to happen is kept inside.
- **Threads**: any thread may use a session. `Storage::keep_saving` is given what saves it, and each platform runs that itself, so saving carries on while Dioxus is stalled. Saving catches up with the clock first, and only records how it went. The player is told when the interface next asks for the `notice`.
- **Whose save it is**: the copy of the game opened last has the save, and any other stops saving. A save that couldn't be read when the game opened is never replaced, because it may be a good one.
- **Seams**: `Storage` is where texts are kept, and also holds the appearance and sound settings, which are up to `ui`. `Clock` is how a session learns the time; it never reads the calendar itself.
- **Tests**: `tests/` opens the game on a pretend computer, from `tests/common`, that keeps its save in memory and whose time passes only when told to. They use the public interface only.
