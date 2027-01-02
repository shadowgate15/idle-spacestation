# UI

The game screen shared by every platform. Keep its dependencies platform-neutral.

- `src/screen.rs` opens the game and places the regions: the headline, a block per service, the central shape and the bottom strip.
- The screen has three layouts, chosen by the space there is and not by the device. They are the same elements arranged by the stylesheets' media queries.
  - The full one shows every region. It needs 1180 by 688 pixels, or 800 in height with touch-sized controls. Below 764 pixels in height, or 820 with touch-sized controls and up to 80 more where a tablet's own bars and window buttons take room, it closes up its service blocks so that no two overlap. A few rules adjust it for touch, and the development tools take less room where it is narrowest.
  - The compact one is for anything smaller. It keeps the shape in view and shows the other regions one at a time, with the shape on the left and the list of regions down the right. It has the same condition everywhere. A few rules adjust it below 720 pixels wide. At 400 pixels high or less, the automation dialog puts the order beside its heading, since every service doesn't fit below it.
  - The upright one is a compact one for a screen whose height is at least nine tenths of its width. The shape is on top, the region below it and the list along the bottom, in one row from 600 pixels wide and in rows of three below that. It needs 360 by 600 pixels. Its rules come after the compact one's in each stylesheet and also have one condition everywhere, which takes in every screen below 560 pixels wide because the compact one never fits there. A few more rules adjust it below 560 and 400 pixels wide.
  - Where none fits, `src/too_small.rs` asks for more room, unless the player is typing: a phone's keyboard may be what takes it.
- The page covers a phone's whole screen, notch and all. Anything that reaches an edge keeps clear of it with the `--edge-` sizes in `theme.css`.
- `src/panels.rs` holds which region a compact screen shows, the list the player picks it from, and the key figures under the shape.
- Under `pointer: coarse`, everything that can be pressed is at least 44 pixels in both directions, apart from the development tools.
- `src/game_state.rs` opens the session and turns its changes into signals. Components read `use_game().view()` and send player actions with `apply`; the rules are in [`packages/game`](../game), and resuming and saving are in [`packages/session`](../session).
- `src/wait.rs` shares the way to wait that each platform crate supplies. The session measures how much time has really passed.
- `src/shape.rs` works out the central shape's outline from the balance. All easing and drifting is CSS, in `shape.css`, so it runs no code while nothing changes.
- `src/storage.rs` shares the storage that each platform crate supplies. The session keeps the station in it, and the appearance and the sound settings are kept there too.
- `src/settings.rs` is the panel for the station's name, the appearance, sound, another device and starting over. `src/appearance.rs` holds and stores the appearance, apart from the station's save.
- `src/copied_station.rs` is the part of the settings that copies the station as text and puts a pasted one in its place, once the player has seen both and agreed. `copy.js` reaches the clipboard. Where it can't, the player copies the text by hand.
- `src/sound/` is the station's hum and the short cues for events. Rust decides what should be heard, and `engine.js` generates it with Web Audio, so there are no sound files. Browsers stay silent until the player first presses something; the desktop app doesn't.
- `src/automation.rs` is the dialog in which automation is bought and configured, and the button in the strip that opens it.
- `src/absence.rs` is the dialog that tells a returning player what the station did while the game was closed, the computer asleep or the station on its way from another device.
- `src/launch.rs` is where the new station is named and launched, the closing screen that follows and what construction's block shows from then on, which can open the closing screen again.
- `src/dialog.rs` decides which dialog shows, an absence before any the player opened, and holds the box they share. The rest of the screen is `inert` exactly while one shows. It moves the focus in, keeps it inside and puts it back afterwards. A new dialog says there what is in it, and a `DialogButton` opens it.
- `src/notice.rs` tells the player about trouble with their save: it couldn't be used or reached, saving has stopped working, or a newer copy of the game has taken it over.
- `src/update_needed.rs` takes the whole screen's place when the save is from a newer version of the game, and asks the player to update.
- `src/service_block.rs` is a service's corner of the screen: its offer, how it runs, its crew and power controls and its upgrade.
- `src/construction_block.rs` is construction's corner, which reads where construction stands from the view's one value and also decides where the focus goes when a stage finishes. `src/stage.rs` is what it shows in place of an upgrade: the button that starts a stage, and the progress of the one under way.
- `src/development_tools.rs` shows the commit a development build was made from, followed by "edited" if it had uncommitted changes, and skips ahead. Release builds leave it out. `build.rs` works out the commit, and runs again whenever it or any package changes. While `dx serve` runs, neither a commit nor a hot-reloaded change rebuilds the app, so neither updates the label. Rebuild before taking a screenshot as evidence.
- Each region has its own module in `src/` and its own stylesheet in `assets/styling/`.
- `src/format.rs` writes quantities with their units.
- `assets/styling/theme.css` defines the color tokens and fonts.
- `assets/fonts/` holds Anybody and Instrument Sans, complete variable fonts from [Google Fonts](https://github.com/google/fonts) compressed to WOFF2, with their licenses. The folder is bundled whole so the licenses ship with the app.
