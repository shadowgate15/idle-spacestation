# UI

The game screen shared by every platform. Keep its dependencies platform-neutral.

- `src/screen.rs` places the regions: the headline, a block per service, the central shape and the bottom strip.
- The screen has two layouts, chosen by the space there is and not by the device. The full one shows every region and needs 1180 by 688 pixels, or 800 in height with touch-sized controls. The compact one keeps the shape in view and shows the other regions one at a time. Below 560 pixels wide, `src/too_narrow.rs` asks for more width. Both layouts are the same elements arranged by the stylesheets' media queries. The compact one has the same condition everywhere. Below 764 pixels in height, or 820 with touch-sized controls, the full one closes up its service blocks so that no two overlap. A few rules adjust the compact one below 720 pixels wide, or adjust the full one for touch. The development tools also take less room in the narrowest full one. At 400 pixels high or less, the automation dialog puts the order beside its heading, since every service doesn't fit below it.
- The page covers a phone's whole screen, notch and all. Anything that reaches an edge keeps clear of it with the `--edge-` sizes in `theme.css`.
- `src/panels.rs` holds which region a compact screen shows, the list the player picks it from, and the key figures under the shape.
- Under `pointer: coarse`, everything that can be pressed is at least 44 pixels in both directions, apart from the development tools.
- `src/game_state.rs` holds the station and shares it. Components read `use_game().view()` and send player actions with `apply`; the rules are in `packages/game`.
- `src/live_station.rs` is the station itself, shared between the interface and saving.
- `src/clock.rs` is how each platform crate tells the game how much time has passed. It checks a timer against the calendar, because many computers stop their timers while asleep.
- `src/shape.rs` works out the central shape's outline from the balance. All easing and drifting is CSS, in `shape.css`, so it runs no code while nothing changes.
- `src/saving.rs` resumes the station and saves it through the storage each platform crate supplies. Each platform runs the saves itself, so they carry on while Dioxus is stalled. The copy of the game opened last has the save, and any other stops saving.
- `src/settings.rs` is the panel for the station's name, the appearance, sound and starting over. `src/appearance.rs` holds and stores the appearance, apart from the station's save.
- `src/sound/` is the station's hum and the short cues for events. Rust decides what should be heard, and `engine.js` generates it with Web Audio, so there are no sound files. Browsers stay silent until the player first presses something; the desktop app doesn't.
- `src/automation.rs` is the dialog in which automation is bought and configured, and the button in the strip that opens it. The rest of the screen is `inert` while it is open.
- `src/absence.rs` is the dialog that tells a returning player what the station did while the game was closed or the computer asleep.
- `src/launch.rs` is where the new station is named and launched, the closing screen that follows and what construction's block shows from then on, which can open the closing screen again.
- `src/dialog.rs` is the box all three dialogs share, which keeps the focus inside.
- `src/notice.rs` tells the player about trouble with their save: it couldn't be used or reached, saving has stopped working, or a newer copy of the game has taken it over.
- `src/stage.rs` is what construction's block shows in place of an upgrade: the button that starts a stage, the progress of the one under way, and where the focus goes when it finishes.
- `src/development_tools.rs` shows the commit a development build was made from, followed by "edited" if it had uncommitted changes, and skips ahead. Release builds leave it out. `build.rs` works out the commit, and runs again whenever it or any package changes. While `dx serve` runs, neither a commit nor a hot-reloaded change rebuilds the app, so neither updates the label. Rebuild before taking a screenshot as evidence.
- Each region has its own module in `src/` and its own stylesheet in `assets/styling/`.
- `src/format.rs` writes quantities with their units.
- `assets/styling/theme.css` defines the color tokens and fonts.
- `assets/fonts/` holds Anybody and Instrument Sans, complete variable fonts from [Google Fonts](https://github.com/google/fonts) compressed to WOFF2, with their licenses. The folder is bundled whole so the licenses ship with the app.
