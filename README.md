# Aiguillage (`fili-branch`)

<p align="center"><img src="docs/screenshot.png" alt="Aiguillage: branches to merge and the commit tree" width="820"></p>

The git projects of the machine in one window: a sidebar of repositories (your favorites in their own section at the top, set with the star of a row or `Ctrl+D`; then those with branches waiting), and for the open one the branches that are **not merged yet** into the default branch, each with

- how far it is (`+3 −1`: commits ahead and behind) and its last commit;
- whether merging it **would conflict** (`git merge-tree`, nothing is written to your working tree);
- what is known of its **tests**: the checks of GitHub for a pushed branch (`gh`, optional), or the test command of the repository run here on demand in a temporary worktree (`make check`, `make test` or `cargo test`; `.git/fili-branch-test` overrides it, `none` turns it off);
- merged means reachable from the local default branch or from `origin`'s; the remotes are fetched in the background (`git fetch --prune`, every ten minutes at most and on Refresh), and a default branch that has diverged from `origin` is pointed out;
- the state of its **pull request** (`gh`, optional: merged, closed, open): branches whose PR is over and that have not moved since are hidden by default and no longer counted in the sidebar;
- a **trash** button: deletes the branch here and/or on origin (never a trunk, nor the branch you are on); Undo recreates it at its commit;
- a third panel, the **tree**: the commit graph of the selected branch and the default branch (all branches when none is selected), with the lanes, merges and the branches and tags that sit on each commit;
- a **Merge** button: a `--no-ff` merge into the default branch. It is done in a temporary worktree when that branch is not the one you are on, so your checkout and its uncommitted work stay as they are. Nothing is ever pushed, and **Undo** puts the branch back (only if nothing was committed on it since).

Also: copy the name of a branch, open the folder of a repository, and move through the whole window from the keyboard.

Settings, optional: `~/.config/filigrane/fili-branch.toml`

```toml
[branch]
roots = ["~/Projects"]   # the folders searched for git repositories
depth = 3                # how many levels down

[defaults]               # the branch merges go to, per repository (folder name), when it is not what the remote says
# myproject = "develop"
```

The same choice for one clone: put the branch name in `.git/fili-branch-default`. The merge dialog also lets you pick another trunk (`main`, `develop`, `master`) for one merge.

Without the window: `fili-branch list|show|test|merge|undo` (`fili-branch help`), and `fili-branch ctl` drives an open window.

## On the Filigrane desktop

- The whole menu of the window, shortcuts included, in the global menu of the fili-bar.
- **`ctl`**: `fili-branch ctl …` drives the open window with named commands, listed in `shell/ctl/` (`fili-api show fili-branch`) and
  checked against the code by the CI. Scripts and the assistant call a command by its name instead of reading screenshots or
  simulating keystrokes: faster, more reliable, and far fewer tokens.
- **Lia** (optional): the button of the header, "Ask Lia…" in the menu or Mod+Ctrl+Y opens a session scoped to this
  application, which already knows its commands.
- Named themes, light, dark and accent followed live; header and status bar can be hidden; window buttons, window actions
  panel and Minimize.
- Debug panel (Ctrl+Shift+L) and log; a real bug becomes an incident (nothing is reported without your agreement).
- About card, French translation, optional settings in `~/.config/filigrane/fili-branch.toml`.

Rust + Qt Quick ([Fili.UI](https://github.com/filigrane-os/fili-ui)). `make` builds, `make test` checks, `make dev` then `make run` is the development loop. GPL-3.0-or-later.
