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
- **It works everywhere.** Every feature works on phones, tablets, desktop and the web, by touch as well as by mouse and keyboard. On a phone the game is always played sideways.

## First version

One station in one solar system, from first power-up to first launch. Crew are a simple headcount, not individuals. Which platform it is released on first is still open.

## Future directions

These are ideas, not commitments, but early decisions should leave room for them:

- **Life after launch**: your attention moves to the new station while the old one keeps running as a simplified, hands-off part of your network. Managing older stations directly could come later.
- **Solar systems**: each has its own effects that change how a station needs to be balanced.
- **Trade**: your stations exchange goods with each other.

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

- **`packages/game`**: the station's state and every rule, in plain Rust.
- **`packages/session`**: one sitting of play, from resuming the station to saving it, in plain Rust.
- **`packages/simulator`**: simulated players that measure how the game paces. It isn't part of any app.
- **`packages/ui`**: the shared game screen, with its styles and fonts.
- **`packages/file-storage`**: saving to files, shared by desktop and mobile.
- **`packages/app-icon`**: the app's icon, exported for every platform.
- **`packages/web`**, **`packages/desktop`**, **`packages/mobile`**: an entry point per platform that opens the shared screen, plus anything only that platform needs.

### Running the game

From the repo root:

```bash
dx serve -p desktop
dx serve -p web
dx serve -p mobile --ios # or --android
```

## License

Idle Spacestation is not open source. You may read the code here, but not copy, build or sell the game without permission. See [LICENSE](LICENSE).
