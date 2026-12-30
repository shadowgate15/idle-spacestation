# Desktop

The desktop app's entry point. It opens the game screen from [`ui`](../ui); only desktop-specific code and dependencies belong here.

Run it from the repo root with `dx serve -p desktop`.

The station is saved as `idle-spacestation/station.json` in the user's app data (`~/Library/Application Support` on macOS). To test without touching it on macOS, run the built binary with `HOME` set to an empty folder.
