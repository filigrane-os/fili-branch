# Aiguillage (`fili-branch`)

Aiguillage lists the git repositories of the machine (under `~/Projects` by default) and, for each, the branches that are not merged into its default branch, with their distance to it, whether merging would conflict and what is known of their tests.
- Read and act with the command line, not with the window: `fili-branch list [--json]`, `fili-branch show REPO [--json]` (REPO is a path or the folder's name), `fili-branch test REPO BRANCH` (runs the tests of that branch in a temporary worktree, slow), `fili-branch merge REPO BRANCH`, `fili-branch undo`.
- A merge is a `--no-ff` merge into the default branch of the repository, never pushed. It is refused when it would conflict, when the default branch is checked out with uncommitted changes, or when it is checked out in another worktree. `fili-branch undo` puts the default branch back where it was (only if it has not moved since). Merge only the branch the user names, into the repository they name, and say which; check `fili-branch show` first and tell them if the tests failed or were not run.
- Rules of the repository still apply: never push to `main` without being asked, `fili-branch` does not push anyway.
- `fili-branch ctl [--pid PID] action NAME` drives the open window (refresh, next-branch, merge, run-tests, undo): the same actions as its menu. `merge` only opens the confirmation dialog for the user.
- Test command of a repository: `make check`, else `make test`, else `cargo test`; a different one goes in `.git/fili-branch-test` of that repository (`none` for no tests).
