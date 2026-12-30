# Commits and pull requests

Commit messages and PR titles follow [Conventional Commits](https://www.conventionalcommits.org/), under the rules in `committed.toml`. Scopes are optional and free-form. The subject is imperative and at most 72 characters, including the type.

- **PR titles** become the merge commit's subject on `main`. CI checks the title but not the individual commits, so the hook is the only check on those.
- **Reverts**: write `revert: <original subject>`. `git revert --no-edit` skips the hook and leaves Git's own `Revert "..."` subject, so amend it.

## Hooks

`prek.toml` defines the hooks. `prek install --scope repo` enables them for a clone and all its worktrees; run it if a commit prints no hook output.

- **Staging**: stage with `git add`, then `git commit`. The hook adds formatting fixes to the commit. With `git commit -a` or `git commit <path>` it fixes the files but stops the commit, so run the same command again.
- **Partly staged files**: if a formatting fix collides with unstaged edits, the hook drops the fix and stops the commit. Run `cargo fmt --all && dx fmt`, then stage again.
- **Failures**: fix the cause and commit again, leaving the hooks enabled.
