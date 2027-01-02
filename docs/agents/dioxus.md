# Dioxus conventions

This repo uses Dioxus 0.7, which replaced much of the earlier API (`cx`, `Scope` and `use_state` are gone). Look up API details in Context7, using the 0.7 docs.

The `dioxus` crate and the `dx` CLI are pinned separately, in `Cargo.toml` and `.github/actions/setup/action.yml`. Their patch versions can differ, because some releases are CLI-only.

## Where code goes

- **`packages/game`**: the station's state and every rule, with no Dioxus or platform dependency. `ui` only shows its `View` and sends it `Action`s.
- **`packages/session`**: resuming the station, keeping it up to date, saving it, measuring time and what to tell the player about their save, with no Dioxus. It defines the `Storage` that platforms implement, and it is the only place that reads a timer or the calendar. `ui` only turns its changes into signals.
- **`packages/simulator`**: simulated players that measure how the game paces. No app depends on it.
- **`packages/ui`**: components used by more than one platform. Keep its dependencies platform-neutral.
- **`packages/file-storage`**: saving to files, shared by `desktop` and `mobile`.
- **`packages/app-icon`**: the app's icon, exported for every platform. Its README says where each platform gets its icon and name. Its build-script code also adds the iPhone app's other files from `packages/mobile/ios`.
- **`packages/{web,desktop,mobile}`**: each platform's entry point and platform-specific dependencies. They all open `ui`'s `GameScreen`.

## RSX

- **Loops**: write `for` loops directly in `rsx!` rather than `.map()` iterators.
- **Stylesheets**: each component loads its own file from `packages/ui/assets/styling` with `document::Stylesheet { href: HEADLINE_CSS }`. Load order isn't guaranteed, so don't rely on one file overriding another.
- **Colors**: use the tokens in `theme.css`, the only place colors are defined, apart from the iPhone's launch screen, which a test keeps the same. `dx` compiles its `light-dark()` into variables set beside each `color-scheme` rule, so set `color-scheme` in a stylesheet, never in an inline style.
- **Assets**: `asset!("/assets/...")` paths resolve from the crate's own root, not the workspace root.

## Reactive props

A plain prop read inside `use_memo` or `use_resource` is captured once and goes stale. Type the prop as `ReadSignal<T>` so the hook re-runs when it changes. (`ReadOnlySignal` is the deprecated name.)

## Layouts

Every change to the screen has to work in the full layout, the compact one, the upright one and by touch; `packages/ui/README.md` describes them. Check it in a browser at 1280×800, 844×390, 568×320, 393×852 and 360×600, all but the first with touch emulation.
