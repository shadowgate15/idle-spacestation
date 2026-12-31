# Mobile

The mobile app's entry point. It opens the game screen from [`ui`](../ui); only mobile-specific code and dependencies belong here.

The station and the player's settings are saved in the folder the system gives the app, and at once whenever the player leaves it.

The app stays sideways, because the game doesn't fit a phone held upright. Where the system doesn't allow that, the game asks the player to turn it if there is too little width.

iOS stops apps built with the iOS 27 SDK or later as they open, unless they take part in scenes. Dioxus 0.7 doesn't, so `src/scene.rs` and `Dioxus.toml` do it here until it does.

Run it from the repo root with `dx serve -p mobile --ios` or `dx serve -p mobile --android`.

To compile and lint the iPhone code without a Mac, run `scripts/lint-ios.sh` from the repo root. CI runs it too. It doesn't open the app, so try launch changes in a simulator, as below.

## Testing an iPhone build

On a Mac, from the repo root:

```bash
dx build -p mobile --ios
packages/mobile/test-in-simulator.sh target/dx/mobile/debug/ios/Mobile.app
```

The script opens the build in a new simulator, takes a screenshot, then deletes the simulator. It fails if the app closes, or if the simulator holds any other build before or after the test. It can't tell whether the game looks right, so look at the screenshot: `target/simulator-screenshot.png`, unless you give another path as a second argument.

Use it instead of `simctl install`, even with a simulator's ID. `dx serve -p mobile --ios` installs to whichever simulator is `booted`, so one running in another checkout can replace the build you are testing. The script keeps its simulator in a private device set, which `booted` can't reach.
