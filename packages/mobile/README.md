# Mobile

The mobile app's entry point. It opens the game screen from [`ui`](../ui); only mobile-specific code and dependencies belong here.

The station and the player's settings are saved in the folder the system gives the app, and at once whenever the player leaves it.

iOS stops apps built with the iOS 27 SDK or later as they open, unless they take part in scenes. Dioxus 0.7 doesn't, so `src/scene.rs` and `Dioxus.toml` do it here until it does.

Run it from the repo root with `dx serve -p mobile --ios` or `dx serve -p mobile --android`.
