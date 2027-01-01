# Idle Spacestation

An incremental game in which the player is a space station, built as a Cargo workspace of Dioxus 0.7 apps (`packages/{web,desktop,mobile}`) sharing one `ui` crate. The rules live in `packages/game`.

## Commands

Run from the repo root:

- **Typecheck**: `cargo check --workspace`
- **Check iPhone code**: `scripts/lint-ios.sh`, on Linux or a Mac. The typecheck skips it.
- **Serve**: `dx serve -p web`, `dx serve -p desktop`, or `dx serve -p mobile --ios` (or `--android`)

## Read when

- **Writing or reviewing Rust, RSX or CSS**: [docs/agents/dioxus.md](docs/agents/dioxus.md)
- **Changing costs, rates, rules or what the player can do, or judging how the game paces**: [.claude/skills/measure-pacing/SKILL.md](.claude/skills/measure-pacing/SKILL.md)
- **Changing a type, limit or tuned value that a saved station depends on, or a save test fails**: [packages/game/README.md](packages/game/README.md#changing-what-is-saved)
- **Running or testing the iPhone app in a simulator**: [packages/mobile/README.md](packages/mobile/README.md)
- **Naming a game concept, editing `GLOSSARY.md` or an ADR, or implementing a spec**: [docs/agents/domain.md](docs/agents/domain.md). Glossary and ADR edits happen in a worktree, never in the main checkout.
- **Committing, reverting or opening a PR**: [docs/agents/commits.md](docs/agents/commits.md)
- **Creating, reading or updating a GitHub issue, map or spec**: [docs/agents/issue-tracker.md](docs/agents/issue-tracker.md)
- **Applying triage labels**: [docs/agents/triage-labels.md](docs/agents/triage-labels.md)
