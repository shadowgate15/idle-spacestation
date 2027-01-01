# Web

The web app's entry point. It opens the game screen from [`ui`](../ui); only web-specific code and dependencies belong here.

Run it from the repo root with `dx serve -p web`.

The station is saved in local storage as `idle-spacestation.station`. One that can't be used is set aside beside it, as `idle-spacestation.station.damaged.<milliseconds since 1970>`. `src/storage.rs` implements the `Storage` that [`session`](../session) defines.
