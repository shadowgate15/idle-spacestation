# Idle Spacestation

An incremental game where you are a space station. Not its commander: the station itself, the intelligence that runs it.

You start small and grow by keeping your systems in balance. Power feeds your services, services support your crew, and crew keep your services running. Every upgrade strains something else, so the question is always what to grow next and what has to grow with it. Grow far enough and you can launch a station of your own.

## Core loop

1. **Balance** power, services and crew.
2. **Upgrade** them, which moves the bottleneck somewhere new.
3. **Automate** what you used to do by hand.
4. **Launch** a new station.

## Principles

- **Balance is the game.** The interesting decisions come from systems that depend on each other, not from picking the next item on a list.
- **Imbalance slows you down; it never destroys.** A badly balanced station is inefficient, but nothing is lost.
- **Hands-on early, hands-off later.** Automation is earned, and the station keeps making progress while you're away.
- **The interface is the station.** The game looks like a control panel, with a grounded sci-fi tone and dry humor.

## First version

One station in one solar system, from first power-up to first launch. Crew are a simple headcount, not individuals. Steam is the first intended release.

## Future directions

These are ideas, not commitments, but early decisions should leave room for them:

- **Life after launch**: your attention moves to the new station while the old one keeps running as a simplified, hands-off part of your network. Managing older stations directly could come later.
- **Solar systems**: each has its own effects that change how a station needs to be balanced.
- **Trade**: your stations exchange goods with each other.
- **Mobile**: Android and iOS releases after Steam.

See [GLOSSARY.md](GLOSSARY.md) for the project's vocabulary.

## Development

### Setup

You need [rustup](https://rustup.rs), the [Dioxus CLI](https://dioxuslabs.com/learn/0.7/getting_started/) (`dx`) and [prek](https://prek.j178.dev). Enable the Git hooks once per clone:

```bash
brew install prek
prek install --scope repo
```

The hooks format and lint your code and check that commit messages follow [Conventional Commits](https://www.conventionalcommits.org/). CI runs the same checks, plus tests and builds, but checks only the PR title, not each commit message.

### Workspace layout

Your new workspace contains a member crate for each of the web, desktop and mobile platforms, and a `ui` crate for components that are shared between multiple platforms:

```
your_project/
├─ README.md
├─ Cargo.toml
└─ packages/
   ├─ web/
   │  └─ ... # Web specific UI/logic
   ├─ desktop/
   │  └─ ... # Desktop specific UI/logic
   ├─ mobile/
   │  └─ ... # Mobile specific UI/logic
   └─  ui/
      └─ ... # Component shared between multiple platforms
```

### Platform crates

Each platform crate contains the entry point for the platform, and any assets, components and dependencies that are specific to that platform. For example, the desktop crate in the workspace looks something like this:

```
desktop/ # The desktop crate contains all platform specific UI, logic and dependencies for the desktop app
├─ assets/ # Assets used by the desktop app - Any platform specific assets should go in this folder
├─ src/
│  ├─ main.rs # The entrypoint for the desktop app. It also defines the routes for the desktop platform
│  ├─ views/ # The views each route will render in the desktop version of the app
│  │  ├─ mod.rs # Defines the module for the views route and re-exports the components for each route
│  │  ├─ blog.rs # The component that will render at the /blog/:id route
│  │  ├─ home.rs # The component that will render at the / route
├─ Cargo.toml # The desktop crate's Cargo.toml - This should include all desktop specific dependencies
```

When you start developing with the workspace setup each of the platform crates will look almost identical. The UI starts out exactly the same on all platforms. However, as you continue developing your application, this setup makes it easy to let the views for each platform change independently.

### Shared UI crate

The workspace contains a `ui` crate with components that are shared between multiple platforms. You should put any UI elements you want to use in multiple platforms in this crate. You can also put some shared client side logic in this crate, but be careful to not pull in platform specific dependencies. The `ui` crate starts out something like this:

```
ui/
├─ src/
│  ├─ lib.rs # The entrypoint for the ui crate
│  ├─ hero.rs # The Hero component that will be used in every platform
│  ├─ navbar.rs # The Navbar component that will be used in the layout of every platform's router
```

#### Serving Your App

Navigate to the platform crate of your choice:
```bash
cd web
```

and serve:

```bash
dx serve
```

