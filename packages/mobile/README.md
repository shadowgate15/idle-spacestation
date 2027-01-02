# Mobile

The mobile app's entry point. It opens the game screen from [`ui`](../ui); only mobile-specific code and dependencies belong here.

The station and the player's settings are saved in the folder the system gives the app, and at once whenever the player leaves it.

The app stays sideways, because the game doesn't fit a phone held upright. Where the system doesn't allow that, the game asks the player to turn it or widen its window if there is too little width.

On an iPad the app can be a window, with buttons over its top left corner. `src/window_controls.rs` keeps the game clear of them.

iOS stops apps built with the iOS 27 SDK or later as they open, unless they take part in scenes. Dioxus 0.7 doesn't, so `src/scene.rs` and `ios/Info.plist` do it here until it does.

iOS ends the game's page to free memory, mostly while the player is in another app. Dioxus 0.7 leaves a blank screen then, so `src/page.rs` opens the page again until it does.

`ios` holds what Apple asks of an app: `Info.plist` with its settings, `PrivacyInfo.xcprivacy`, and `Assets.xcassets` with the icon and the launch screen's color. `dx` copies the first, and the build script adds the others. The [app icon's README](../app-icon/README.md) says how to change the icon.

Run it from the repo root with `dx serve -p mobile --ios` or `dx serve -p mobile --android`.

To compile and lint the iPhone code without a Mac, run `scripts/lint-ios.sh` from the repo root. CI runs it too. It doesn't open the app, so try launch changes in a simulator, as below.

## Building for an upload to Apple

On a Mac, from the repo root:

```bash
packages/mobile/build-for-apple.sh
```

It makes a release build for real devices, adds the details of Xcode that Apple looks for, and fails on problems that Apple would reject the upload for. It doesn't sign or upload the app, so Apple may still find others. Signing has to come after it, because it changes the app.

- **For every upload**, raise the build number, `CFBundleVersion` in `ios/Info.plist`.
- **For a new version**, also change `version` in `Cargo.toml` and `CFBundleShortVersionString` in `ios/Info.plist`. A test fails if they differ.
- **The oldest iOS** the app installs on is 18.0, because nothing older has been tested. It is `MinimumOSVersion` in `ios/Info.plist`, and `.cargo/config.toml` builds the code for it.
- **If the build fails over a missing reason**, a library has started to use a function that Apple wants explained. Find out what for, then add the matching reason to `ios/PrivacyInfo.xcprivacy`.

## Testing an iPhone or iPad build

On a Mac, from the repo root:

```bash
dx build -p mobile --ios
packages/mobile/test-in-simulator.sh target/dx/mobile/debug/ios/Mobile.app
```

For a release build, add `--release` to the first command and use `release` in place of `debug` in the second.

The script opens the build in a new simulator, takes a screenshot of the launch screen and one of the game, then ends the game's page as iOS may, takes one of the page opened again, and deletes the simulator. It fails if the app closes, if the page isn't opened again, or if the simulator holds any other build before or after the test. It can't tell whether the game looks right, so look at the screenshots: `target/simulator-screenshot.png`, unless you give another path as a second argument, and those beside it ending in `-launch` and `-reopened`.

It simulates an iPhone 16 on the newest installed iOS that it runs, in light mode. Options before the build's path change that, and each can be left out:

```bash
packages/mobile/test-in-simulator.sh --device "iPad mini (A17 Pro)" --ios 18.5 --appearance dark \
    target/dx/mobile/debug/ios/Mobile.app
```

`xcrun simctl list devicetypes runtimes` shows the devices and the iOS versions installed.

Use it instead of `simctl install`, even with a simulator's ID. `dx serve -p mobile --ios` installs to whichever simulator is `booted`, so one running in another checkout can replace the build you are testing. The script keeps its simulator in a private device set, which `booted` can't reach.
