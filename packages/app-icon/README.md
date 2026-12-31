# App icon

`icon.svg` is the app's icon, and every other image of it is drawn from it. After changing it, run this from the repo root and commit what it changes:

```bash
cargo run -p app-icon --example export
```

A test fails while an export doesn't match. `tests/drawing` holds the sizes and shapes. The `.xml` files in `exports/android`, the `.strings` file in `exports/ios` and the web's `manifest.webmanifest` are written by hand. The first and last also hold the background color, so change it there too.

## Where each platform gets its icon and name

| Platform | Icon | Name |
| --- | --- | --- |
| iPhone, iPad | `exports/ios`, added by `mobile`'s build script and listed in its `Dioxus.toml` | `exports/ios/en.lproj/InfoPlist.strings` |
| Android | `exports/android`, added by `mobile`'s build script | `exports/android/res/values/strings.xml` |
| Mac | `exports/macos`, added by `desktop`'s build script or `dx bundle` | `packages/desktop/Info.plist` and `Dioxus.toml` |
| Windows | `exports/windows`, from `packages/desktop/Dioxus.toml` | `packages/desktop/Dioxus.toml` |
| Linux | `exports/linux`, from `packages/desktop/Dioxus.toml` and `main.rs` | `packages/desktop/idle-spacestation.desktop.hbs` |
| Web | `packages/web/assets/icon` | `manifest.webmanifest` there, `packages/web/Dioxus.toml` and `src/main.rs` |

Phones cut off longer names, so there the app is "Spacestation". Everywhere else it is "Idle Spacestation".

The build scripts are there because `dx` 0.7 has no setting for a phone app's icon or name, and gives a Mac app its icon only in `dx bundle`. The desktop app's `Info.plist` replaces the one `dx` would write for a served Mac app, so a new version number or a permission has to be added to it by hand.

Windows installers from `dx bundle` would still say "IdleSpacestation" and have a default icon. That takes installer templates of our own, which can wait until there is an installer.
