# Dioxus conventions

This repo uses Dioxus 0.7, which replaced much of the earlier API (`cx`, `Scope` and `use_state` are gone). Look up API details in Context7, using the 0.7 docs.

The `dioxus` crate and the `dx` CLI are pinned separately, in `Cargo.toml` and `.github/actions/setup/action.yml`. Their patch versions can differ, because some releases are CLI-only.

## Where code goes

- **`packages/ui`**: components used by more than one platform. Keep its dependencies platform-neutral.
- **`packages/{web,desktop,mobile}`**: each platform's entry point, `Route` enum, views, assets and platform-specific dependencies.

## RSX

- **Loops**: write `for` loops directly in `rsx!` rather than `.map()` iterators.
- **Navigation**: use `Link { to: Route::Home {}, "Home" }` for in-app links. `ui` has no `Route`, so its components take links as `children` (see `Navbar`).
- **Stylesheets**: load CSS with `document::Stylesheet { href: MAIN_CSS }`.
- **Assets**: `asset!("/assets/...")` paths resolve from the crate's own root, not the workspace root.

## Reactive props

A plain prop read inside `use_memo` or `use_resource` is captured once and goes stale. Type the prop as `ReadSignal<T>` so the hook re-runs when it changes. (`ReadOnlySignal` is the deprecated name.)
