# Mobile

The mobile app's entry point. It opens the game screen from [`ui`](../ui); only mobile-specific code and dependencies belong here.

The station and the player's settings are saved in the folder the system gives the app, and at once whenever the player leaves it.

The app stays sideways, because the game doesn't fit a phone held upright. Where the system doesn't allow that, the game asks the player to turn it if there is too little width.

Run it from the repo root with `dx serve -p mobile --ios` or `dx serve -p mobile --android`.
