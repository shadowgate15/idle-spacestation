# UI

The game screen shared by every platform. Keep its dependencies platform-neutral.

- `src/screen.rs` places the regions: the headline, a block per service, the central shape and the bottom strip.
- Each region has its own module in `src/` and its own stylesheet in `assets/styling/`.
- `assets/styling/theme.css` defines the color tokens and fonts.
- `assets/fonts/` holds Anybody and Instrument Sans, complete variable fonts from [Google Fonts](https://github.com/google/fonts) compressed to WOFF2, with their licenses. The folder is bundled whole so the licenses ship with the app.
