//! Everything Aiguillage knows about git, by calling the `git` program (never a library: same behaviour as the terminal, nothing
//! to link). Repositories are found under the configured roots; for each one the branches that are not merged into the default
//! branch are listed, with their distance to it, whether merging them would conflict (`git merge-tree`, the working tree is
//! never touched) and what is known of their tests (see checks.rs). A merge is done in a temporary worktree when the default
//! branch is not the one checked out, so the user's own checkout and its changes stay as they are.
use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

use serde_json::{Value, json};

/// Runs `git -C dir args...`: (success, stdout, stderr)
pub fn git(dir: &Path, args: &[&str]) -> (bool, String, String) {
    match Command::new("git").arg("-C").arg(dir).args(args).stdin(Stdio::null()).env("LC_ALL", "C").env("GIT_TERMINAL_PROMPT", "0").output() {
        Ok(o) => (o.status.success(), String::from_utf8_lossy(&o.stdout).trim_end().to_string(), String::from_utf8_lossy(&o.stderr).trim().to_string()),
        Err(e) => (false, String::new(), e.to_string()),
    }
}

fn out(dir: &Path, args: &[&str]) -> Option<String> {
    let (ok, o, _) = git(dir, args);
    ok.then_some(o)
}

/// The folders searched for repositories: `roots` of the settings, `~/Projects` by default
pub fn roots() -> Vec<PathBuf> {
    let home = PathBuf::from(std::env::var("HOME").unwrap_or_default());
    let listed = crate::settings::roots();
    if listed.is_empty() { vec![home.join("Projects")] } else { listed.into_iter().map(|r| expand(&r, &home)).collect() }
}

fn expand(path: &str, home: &Path) -> PathBuf {
    match path.strip_prefix("~/") {
        Some(rest) => home.join(rest),
        None if path == "~" => home.to_path_buf(),
        None => PathBuf::from(path),
    }
}

/// Folders that are never searched: dependencies and build output hold clones that are nobody's project
const SKIPPED: [&str; 8] = ["node_modules", "target", ".cache", ".cargo", ".rustup", "vendor", "build", "dist"];

/// The repositories (folders holding a `.git` directory) under the roots, down to `depth` levels; a repository is not searched
/// inside (its submodules and worktrees are not projects of their own)
pub fn discover(roots: &[PathBuf], depth: usize) -> Vec<PathBuf> {
    fn walk(dir: &Path, depth: usize, found: &mut Vec<PathBuf>, seen: &mut HashSet<PathBuf>) {
        if dir.join(".git").is_dir() {
            if seen.insert(dir.to_path_buf()) {
                found.push(dir.to_path_buf());
            }
            return;
        }
        if depth == 0 {
            return;
        }
        let Ok(read) = fs::read_dir(dir) else { return };
        let mut children: Vec<PathBuf> = read
            .flatten()
            .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
            .filter(|e| {
                let n = e.file_name().to_string_lossy().into_owned();
                !n.starts_with('.') && !SKIPPED.contains(&n.as_str())
            })
            .map(|e| e.path())
            .collect();
        children.sort();
        for c in children {
            walk(&c, depth - 1, found, seen);
        }
    }
    let (mut found, mut seen) = (Vec::new(), HashSet::new());
    for r in roots {
        walk(r, depth, &mut found, &mut seen);
    }
    found.sort();
    found
}

/// The default branch: the one the user chose for this repository (`.git/fili-branch-default`, or `[defaults]` of the settings),
/// else what `origin/HEAD` points to, else `main`, `master`, `develop`, else the checked-out one
pub fn default_branch(repo: &Path) -> Option<String> {
    let chosen = fs::read_to_string(repo.join(".git/fili-branch-default")).ok().map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
        .or_else(|| repo.file_name().and_then(|n| crate::settings::default_for(&n.to_string_lossy())));
    if let Some(b) = chosen
        && (exists(repo, &format!("refs/heads/{b}")) || exists(repo, &format!("refs/remotes/origin/{b}"))) {
            return Some(b);
        }
    remote_default_branch(repo)
}

fn remote_default_branch(repo: &Path) -> Option<String> {
    if let Some(r) = out(repo, &["symbolic-ref", "--short", "refs/remotes/origin/HEAD"])
        && let Some(name) = r.strip_prefix("origin/")
            && (exists(repo, &format!("refs/heads/{name}")) || exists(repo, &format!("refs/remotes/origin/{name}"))) {
                return Some(name.to_string());
            }
    for name in ["main", "master", "develop"] {
        if exists(repo, &format!("refs/heads/{name}")) || exists(repo, &format!("refs/remotes/origin/{name}")) {
            return Some(name.to_string());
        }
    }
    current_branch(repo)
}

pub fn current_branch(repo: &Path) -> Option<String> {
    out(repo, &["symbolic-ref", "--short", "-q", "HEAD"]).filter(|b| !b.is_empty())
}

fn exists(repo: &Path, full: &str) -> bool {
    git(repo, &["show-ref", "--verify", "--quiet", full]).0
}

/// Whether the working tree has changes (tracked files modified, staged, or untracked files that are not ignored)
pub fn dirty(repo: &Path) -> bool {
    out(repo, &["status", "--porcelain", "--untracked-files=normal"]).is_some_and(|s| !s.is_empty())
}

/// `owner/name` of the GitHub remote `origin`, when it is one
pub fn github_slug(repo: &Path) -> Option<String> {
    let url = out(repo, &["remote", "get-url", "origin"])?;
    let rest = url.strip_prefix("git@github.com:").or_else(|| url.strip_prefix("https://github.com/")).or_else(|| url.strip_prefix("ssh://git@github.com/"))?;
    let slug = rest.trim_end_matches('/').trim_end_matches(".git");
    (slug.split('/').count() == 2).then(|| slug.to_string())
}

/// The ref the default branch is compared with: the local branch, unless it is behind the remote one (a pull request merged on the
/// forge, nobody pulled yet: what is merged there counts as merged), or does not exist
fn base_ref(repo: &Path, default: &str) -> String {
    let remote = format!("origin/{default}");
    if !exists(repo, &format!("refs/heads/{default}")) {
        return remote;
    }
    if behind_remote(repo, default) { remote } else { default.to_string() }
}

/// The local default branch is strictly behind its remote one (so it can be fast-forwarded)
fn behind_remote(repo: &Path, default: &str) -> bool {
    let (local, remote) = (format!("refs/heads/{default}"), format!("refs/remotes/origin/{default}"));
    exists(repo, &remote) && git(repo, &["rev-parse", &local]).1 != git(repo, &["rev-parse", &remote]).1 && git(repo, &["merge-base", "--is-ancestor", &local, &remote]).0
}

/// Brings the local default branch up to its remote one when it is only behind (never rewrites anything: a fast-forward)
fn fast_forward(repo: &Path, default: &str) -> Result<(), String> {
    if !behind_remote(repo, default) {
        return Ok(());
    }
    let (local, remote) = (format!("refs/heads/{default}"), format!("origin/{default}"));
    if checked_out_at(repo, default).is_some() {
        let (ok, _, err) = git(repo, &["merge", "--ff-only", &remote]);
        return if ok { Ok(()) } else { Err(err) };
    }
    let old = out(repo, &["rev-parse", &local]).ok_or("cannot read the default branch")?;
    let new = out(repo, &["rev-parse", &remote]).ok_or("cannot read the remote branch")?;
    let (ok, _, err) = git(repo, &["update-ref", "-m", "fast-forward to the remote", &local, &new, &old]);
    if ok { Ok(()) } else { Err(err) }
}

pub struct Branch {
    /// What the user calls it: `feature` or `origin/feature` for a branch that exists only on the remote
    pub name: String,
    pub remote_only: bool,
    pub sha: String,
    pub ahead: u32,
    pub behind: u32,
    pub subject: String,
    pub author: String,
    /// Unix time of the last commit
    pub time: i64,
    pub current: bool,
    /// The branch and its remote counterpart point to the same commit (so what the forge says about it is about this)
    pub pushed: bool,
}

/// What a branch can be merged into to count as merged: the local default branch and its remote counterpart, those that exist
fn trunks(repo: &Path, default: &str) -> Vec<String> {
    let mut v = Vec::new();
    if exists(repo, &format!("refs/heads/{default}")) {
        v.push(format!("refs/heads/{default}"));
    }
    if exists(repo, &format!("refs/remotes/origin/{default}")) {
        v.push(format!("refs/remotes/origin/{default}"));
    }
    v
}

/// `(to push, to pull)` when the local default branch and its remote one each have commits the other lacks
pub fn diverged(repo: &Path, default: &str) -> Option<(u32, u32)> {
    let range = format!("refs/heads/{default}...refs/remotes/origin/{default}");
    let text = out(repo, &["rev-list", "--left-right", "--count", &range])?;
    let mut it = text.split_whitespace().filter_map(|n| n.parse::<u32>().ok());
    let (push, pull) = (it.next()?, it.next()?);
    (push > 0 && pull > 0).then_some((push, pull))
}

/// Updates what is known of `origin` (`git fetch --prune`): only the remote-tracking refs move. Never asks for anything: a remote
/// that needs a password or a passphrase just fails.
pub fn fetch(repo: &Path) -> bool {
    if out(repo, &["remote", "get-url", "origin"]).is_none() {
        return false;
    }
    let mut c = Command::new("git");
    c.arg("-C").arg(repo).args(["-c", "http.lowSpeedLimit=1000", "-c", "http.lowSpeedTime=15", "fetch", "--prune", "--quiet", "--no-recurse-submodules", "origin"]);
    c.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).env("GIT_TERMINAL_PROMPT", "0").env("SSH_ASKPASS_REQUIRE", "never");
    // the user's own ssh command stays; otherwise ssh must not wait for an answer
    if std::env::var_os("GIT_SSH_COMMAND").is_none() && out(repo, &["config", "core.sshCommand"]).is_none() {
        c.env("GIT_SSH_COMMAND", "ssh -oBatchMode=yes -oConnectTimeout=10");
    }
    c.status().is_ok_and(|s| s.success())
}

/// The branches that are not merged into the default branch, newest first
pub fn unmerged(repo: &Path, default: &str) -> Vec<Branch> {
    unmerged_with(repo, default, true)
}

/// `distances` false skips the two git calls per branch (ahead and behind, pushed): enough to count them
fn unmerged_with(repo: &Path, default: &str, distances: bool) -> Vec<Branch> {
    let base = base_ref(repo, default);
    let current = current_branch(repo);
    let fmt = "%(refname)%1f%(objectname)%1f%(committerdate:unix)%1f%(authorname)%1f%(contents:subject)";
    let trunks = trunks(repo, default);
    let format = format!("--format={fmt}");
    let mut args = vec!["for-each-ref", &format];
    // several `--no-merged`: a branch reachable from any of them is left out
    for t in if trunks.is_empty() { std::slice::from_ref(&base) } else { &trunks[..] } {
        args.extend(["--no-merged", t.as_str()]);
    }
    args.extend(["refs/heads", "refs/remotes/origin"]);
    let Some(listing) = out(repo, &args) else { return Vec::new() };
    let mut local: Vec<(String, String)> = Vec::new();
    for l in listing.lines() {
        let f: Vec<&str> = l.split('\u{1f}').collect();
        if let (Some(r), Some(s)) = (f.first().and_then(|r| r.strip_prefix("refs/heads/")), f.get(1)) {
            local.push((r.to_string(), s.to_string()));
        }
    }
    let mut branches = Vec::new();
    for l in listing.lines() {
        let f: Vec<&str> = l.split('\u{1f}').collect();
        let [refname, sha, time, author, subject] = f[..] else { continue };
        let (name, remote_only) = if let Some(n) = refname.strip_prefix("refs/heads/") {
            (n.to_string(), false)
        } else if let Some(n) = refname.strip_prefix("refs/remotes/origin/") {
            // a remote branch that has a local one is shown once, as the local one
            if n == "HEAD" || n == default || local.iter().any(|(l, _)| l == n) {
                continue;
            }
            (format!("origin/{n}"), true)
        } else {
            continue;
        };
        if name == default {
            continue;
        }
        let pushed = distances && !remote_only && out(repo, &["rev-parse", "-q", "--verify", &format!("refs/remotes/origin/{name}")]).is_some_and(|r| r == sha);
        let count = |args: &[&str]| out(repo, args).and_then(|s| s.parse::<u32>().ok()).unwrap_or(0);
        let (behind, ahead) = if distances {
            // ahead: what neither the local default branch nor the remote one has
            let mut own = vec!["rev-list", "--count", sha, "--not"];
            own.extend(trunks.iter().map(String::as_str));
            (count(&["rev-list", "--count", &format!("{sha}..{base}")]), count(&own))
        } else { (0, 0) };
        branches.push(Branch {
            current: current.as_deref() == Some(name.as_str()),
            name,
            remote_only,
            sha: sha.to_string(),
            ahead,
            behind,
            subject: subject.to_string(),
            author: author.to_string(),
            time: time.parse().unwrap_or(0),
            pushed,
        });
    }
    branches.sort_by_key(|b| std::cmp::Reverse(b.time));
    branches
}

/// Merging `branch` into the default branch: `Ok(files)` is clean (a branch that adds nothing counts as clean), `Err(files)` are the
/// files that would conflict. Nothing is written to the working tree or the branches (only to the object database).
pub fn conflicts(repo: &Path, default: &str, branch: &str) -> Result<(), Vec<String>> {
    let base = base_ref(repo, default);
    let (ok, o, _) = git(repo, &["merge-tree", "--write-tree", "--name-only", "--no-messages", &base, branch]);
    if ok {
        return Ok(());
    }
    // first line: the tree, then the conflicted files up to the empty line
    let files: Vec<String> = o.lines().skip(1).take_while(|l| !l.is_empty()).map(String::from).collect();
    Err(files)
}

/// Where a branch is checked out, if anywhere: the path of the worktree
fn checked_out_at(repo: &Path, branch: &str) -> Option<PathBuf> {
    let list = out(repo, &["worktree", "list", "--porcelain"])?;
    let mut path = None;
    for l in list.lines() {
        if let Some(p) = l.strip_prefix("worktree ") {
            path = Some(PathBuf::from(p));
        } else if l.strip_prefix("branch refs/heads/") == Some(branch) {
            return path;
        }
    }
    None
}

/// The local branches a merge can go to: the usual trunk names that exist here and the default branch, the default first
pub fn targets(repo: &Path, default: &str) -> Vec<String> {
    let mut v = vec![default.to_string()];
    for b in ["main", "master", "develop"] {
        if !v.iter().any(|x| x == b) && exists(repo, &format!("refs/heads/{b}")) {
            v.push(b.to_string());
        }
    }
    v
}

/// Whether the merge can be done now, and if not why (a sentence for the user)
pub fn merge_blocker(repo: &Path, default: &str, branch: &str) -> Option<String> {
    if let Err(files) = conflicts(repo, default, branch) {
        return Some(if files.is_empty() { "The merge would conflict".to_string() } else { format!("The merge would conflict in {}", files.iter().take(3).map(String::as_str).collect::<Vec<_>>().join(", ")) });
    }
    if let Some(at) = checked_out_at(repo, default) {
        if at != repo.canonicalize().unwrap_or_else(|_| repo.to_path_buf()) && at != repo {
            return Some(format!("{default} is checked out in another worktree ({})", at.display()));
        }
        if dirty(repo) {
            return Some(format!("{default} is checked out and has uncommitted changes"));
        }
    }
    None
}

/// What a merge did, to undo it: the default branch and where it pointed before
#[derive(Debug)]
pub struct Merged {
    pub before: String,
    pub after: String,
}

/// Merges `branch` into the default branch with a merge commit (`--no-ff`), never pushes. When the default branch is checked out
/// the merge is done in place (the tree is clean, see `merge_blocker`); otherwise in a temporary worktree and the branch is moved
/// with `update-ref` guarded by its old value, so the user's checkout is not disturbed.
pub fn merge(repo: &Path, default: &str, branch: &str) -> Result<Merged, String> {
    if let Some(why) = merge_blocker(repo, default, branch) {
        return Err(why);
    }
    let local = exists(repo, &format!("refs/heads/{default}"));
    if !local {
        return Err(format!("{default} has no local branch: check it out once with `git switch {default}`"));
    }
    fast_forward(repo, default)?;
    let before = out(repo, &["rev-parse", &format!("refs/heads/{default}")]).ok_or("cannot read the default branch")?;
    let message = format!("Merge branch '{}' into {default}", branch.strip_prefix("origin/").unwrap_or(branch));
    let in_place = checked_out_at(repo, default).is_some();
    if in_place {
        let (ok, _, err) = git(repo, &["merge", "--no-ff", "--no-edit", "-m", &message, branch]);
        if !ok {
            let _ = git(repo, &["merge", "--abort"]);
            return Err(if err.is_empty() { "the merge failed".into() } else { err });
        }
    } else {
        let tmp = temp_dir("merge");
        let tmp_s = tmp.display().to_string();
        let (ok, _, err) = git(repo, &["worktree", "add", "--detach", &tmp_s, &before]);
        if !ok {
            return Err(err);
        }
        let result = (|| {
            let (ok, _, err) = git(&tmp, &["merge", "--no-ff", "--no-edit", "-m", &message, branch]);
            if !ok {
                return Err(if err.is_empty() { "the merge failed".to_string() } else { err });
            }
            let head = out(&tmp, &["rev-parse", "HEAD"]).ok_or("cannot read the merge commit")?;
            let (ok, _, err) = git(repo, &["update-ref", "-m", &message, &format!("refs/heads/{default}"), &head, &before]);
            if ok { Ok(()) } else { Err(err) }
        })();
        let _ = git(repo, &["worktree", "remove", "--force", &tmp_s]);
        let _ = fs::remove_dir_all(&tmp);
        let _ = git(repo, &["worktree", "prune"]);
        result?;
    }
    let after = out(repo, &["rev-parse", &format!("refs/heads/{default}")]).unwrap_or_default();
    Ok(Merged { before, after })
}

/// Puts the default branch back where it was before a merge of ours, only if nothing was committed on it since
pub fn undo_merge(repo: &Path, default: &str, before: &str, after: &str) -> Result<(), String> {
    let full = format!("refs/heads/{default}");
    let now = out(repo, &["rev-parse", &full]).ok_or("cannot read the default branch")?;
    if now != after {
        return Err(format!("{default} moved since the merge: not undone"));
    }
    if checked_out_at(repo, default).is_some() {
        if dirty(repo) {
            return Err(format!("{default} is checked out and has uncommitted changes"));
        }
        let (ok, _, err) = git(repo, &["reset", "--hard", before]);
        return if ok { Ok(()) } else { Err(err) };
    }
    let (ok, _, err) = git(repo, &["update-ref", &full, before, after]);
    if ok { Ok(()) } else { Err(err) }
}

/// What a deletion removed, to put it back: the commit the branch pointed to, and where it was deleted
#[derive(Debug)]
pub struct Deleted {
    pub name: String,
    pub sha: String,
    pub local: bool,
    pub remote: bool,
}

/// The branches that are never deleted from here: the default branch and the usual trunks
fn protected(repo: &Path, default: &str, name: &str) -> bool {
    name == default || ["main", "master", "develop"].contains(&name) || current_branch(repo).as_deref() == Some(name)
}

/// Deletes a branch locally (`git branch -D`: the commits stay reachable by the reflog and by `restore_branch`) and/or on `origin`
/// (`git push origin --delete`). `name` may be `origin/x` for a branch that exists only on the remote.
pub fn delete_branch(repo: &Path, default: &str, name: &str, local: bool, remote: bool) -> Result<Deleted, String> {
    let short = name.strip_prefix("origin/").unwrap_or(name);
    let only_remote = name.starts_with("origin/");
    let (local, remote) = (local && !only_remote, remote || only_remote);
    if !local && !remote {
        return Err("nothing to delete".into());
    }
    if protected(repo, default, short) {
        return Err(format!("{short} is a trunk or the branch you are on: not deleted"));
    }
    let sha_ref = if only_remote { format!("refs/remotes/origin/{short}") } else { format!("refs/heads/{short}") };
    let sha = out(repo, &["rev-parse", "--verify", &sha_ref]).ok_or_else(|| format!("no branch {name}"))?;
    if local {
        if let Some(at) = checked_out_at(repo, short) {
            return Err(format!("{short} is checked out in {}", at.display()));
        }
        let (ok, _, err) = git(repo, &["branch", "-D", short]);
        if !ok {
            return Err(err);
        }
    }
    if remote {
        let (ok, _, err) = git(repo, &["push", "--quiet", "origin", "--delete", short]);
        if !ok {
            // the local deletion is put back: the user asked for both or nothing
            if local {
                let _ = git(repo, &["branch", short, &sha]);
            }
            return Err(if err.is_empty() { "the remote refused the deletion".into() } else { err });
        }
        let _ = git(repo, &["update-ref", "-d", &format!("refs/remotes/origin/{short}")]);
    }
    Ok(Deleted { name: short.to_string(), sha, local, remote })
}

/// Puts back what `delete_branch` removed
pub fn restore_branch(repo: &Path, name: &str, sha: &str, local: bool, remote: bool) -> Result<(), String> {
    if local {
        let (ok, _, err) = git(repo, &["branch", name, sha]);
        if !ok {
            return Err(err);
        }
    }
    if remote {
        let (ok, _, err) = git(repo, &["push", "--quiet", "origin", &format!("{sha}:refs/heads/{name}")]);
        if !ok {
            return Err(err);
        }
        let _ = git(repo, &["fetch", "--quiet", "origin", name]);
    }
    Ok(())
}

/// A new empty folder in the temporary directory of the user
pub fn temp_dir(what: &str) -> PathBuf {
    let base = std::env::var_os("XDG_RUNTIME_DIR").map_or_else(std::env::temp_dir, PathBuf::from);
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    base.join(format!("fili-branch-{what}-{}-{nanos}", std::process::id()))
}

/// The commit graph drawn next to the branches: the last `limit` commits reachable from `branch` and from the default branch (or
/// from every branch when `branch` is empty), newest first, each with the lane it sits in and the lines that cross its row.
/// Row `i` is drawn from its top edge to its bottom edge: `incoming` joins the lanes that were open above to the commit
/// (`[from, to]` columns at the top and at the centre), `outgoing` leaves it towards the lanes open below (`[from, to]` at the centre
/// and at the bottom).
pub fn graph(repo: &Path, default: &str, branch: &str, limit: usize) -> Value {
    // The fields borrow the output of git: one line, no copies
    struct C<'a> {
        sha: &'a str,
        parents: Vec<&'a str>,
        subject: &'a str,
        author: &'a str,
        time: i64,
        refs: Vec<&'a str>,
    }
    let base = base_ref(repo, default);
    let n = format!("-n{limit}");
    let fmt = "--format=%H%x1f%P%x1f%s%x1f%an%x1f%ct%x1f%D";
    let mut args = vec!["log", "--topo-order", "--decorate=short", fmt, &n];
    if branch.is_empty() {
        args.push("--all");
    } else {
        args.push(branch);
        args.push(&base);
    }
    let Some(text) = out(repo, &args) else { return json!([]) };
    // what only the branch holds (shown filled), the rest is shared history
    let own: HashSet<String> = if branch.is_empty() {
        HashSet::new()
    } else {
        let trunks = trunks(repo, default);
        let mut range = vec!["rev-list", branch, "--not"];
        range.extend(trunks.iter().map(String::as_str));
        out(repo, &range).map(|s| s.lines().map(String::from).collect()).unwrap_or_default()
    };
    let commits: Vec<C> = text
        .lines()
        .filter_map(|l| {
            let f: Vec<&str> = l.split('\u{1f}').collect();
            let [sha, parents, subject, author, time, refs] = f[..] else { return None };
            let refs = refs
                .split(", ")
                .map(|r| r.trim_start_matches("HEAD -> "))
                .filter(|r| !r.is_empty() && *r != "HEAD" && !r.ends_with("/HEAD"))
                .collect();
            Some(C { sha, parents: parents.split_whitespace().collect(), subject, author, time: time.parse().unwrap_or(0), refs })
        })
        .collect();
    // Each lane borrows the sha it waits for from the output of git: the copy of the lanes kept per commit copies no string
    let mut lanes: Vec<Option<&str>> = Vec::new();
    let mut rows = Vec::with_capacity(commits.len());
    for c in &commits {
        let before = lanes.clone();
        // the lanes waiting for this commit join it; it sits in the first of them, or in a free lane
        let mine: Vec<usize> = lanes.iter().enumerate().filter(|(_, l)| **l == Some(c.sha)).map(|(i, _)| i).collect();
        let col = mine.first().copied().unwrap_or_else(|| lanes.iter().position(Option::is_none).unwrap_or_else(|| { lanes.push(None); lanes.len() - 1 }));
        for &i in &mine {
            lanes[i] = None;
        }
        // its parents: the first continues in its lane, the others take another lane (or the one already waiting for them)
        let mut leaves: Vec<(usize, usize)> = Vec::new();
        for (k, p) in c.parents.iter().enumerate() {
            if let Some(j) = lanes.iter().position(|l| *l == Some(*p)) {
                leaves.push((col, j));
                continue;
            }
            let j = if k == 0 && lanes.get(col).is_some_and(Option::is_none) { col } else { lanes.iter().position(Option::is_none).unwrap_or_else(|| { lanes.push(None); lanes.len() - 1 }) };
            if j >= lanes.len() {
                lanes.resize(j + 1, None);
            }
            lanes[j] = Some(*p);
            leaves.push((col, j));
        }
        while lanes.last().is_some_and(Option::is_none) {
            lanes.pop();
        }
        let incoming: Vec<[usize; 2]> = before.iter().enumerate().filter_map(|(i, l)| l.map(|s| [i, if s == c.sha { col } else { i }])).collect();
        let leaving: HashSet<usize> = leaves.iter().map(|(_, j)| *j).collect();
        let mut outgoing: Vec<[usize; 2]> = leaves.iter().map(|(a, b)| [*a, *b]).collect();
        for (j, l) in lanes.iter().enumerate() {
            if l.is_some() && !leaving.contains(&j) {
                outgoing.push([j, j]);
            }
        }
        rows.push(json!({
            "sha": c.sha, "short": c.sha.get(..8).unwrap_or(c.sha), "subject": c.subject, "author": c.author, "time": c.time,
            "refs": c.refs, "col": col, "incoming": incoming, "outgoing": outgoing,
            "merge": c.parents.len() > 1, "own": own.contains(c.sha),
            "width": before.len().max(lanes.len()).max(col + 1),
        }));
    }
    json!(rows)
}

/// A repository for the sidebar: path, name, current and default branch, whether it is dirty, the unmerged branches
pub fn summary(repo: &Path) -> Value {
    let name = repo.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let default = default_branch(repo);
    let slug = github_slug(repo);
    let all = default.as_deref().map(|d| unmerged_with(repo, d, false)).unwrap_or_default();
    // the branches whose pull request is over are not "waiting": counted apart (known once GitHub has been asked)
    let finished = all.iter().filter(|b| crate::checks::finished(&crate::checks::pr_of(slug.as_deref(), &b.name), &b.sha)).count();
    let branches = &all[..all.len() - finished.min(all.len())];
    json!({
        "path": repo.display().to_string(),
        "name": name,
        "default": default,
        "current": current_branch(repo),
        "dirty": dirty(repo),
        "diverged": default.as_deref().and_then(|d| diverged(repo, d)).map(|(push, pull)| json!({ "push": push, "pull": pull })),
        "unmerged": branches.len(),
        "finished": finished,
        "github": slug,
    })
}

/// The branches of a repository, with what is known of their merge and tests
pub fn detail(repo: &Path) -> Value {
    let default = default_branch(repo);
    let slug = github_slug(repo);
    let mut s = summary(repo);
    let Some(d) = default else {
        s["branches"] = json!([]);
        return s;
    };
    let tests = crate::checks::detect(repo);
    let branches: Vec<Value> = unmerged(repo, &d)
        .into_iter()
        .map(|b| {
            let conflict = conflicts(repo, &d, &b.name).err();
            let blocker = merge_blocker(repo, &d, &b.name);
            let check = crate::checks::status(repo, slug.as_deref(), &b.sha, b.pushed);
            let pr = crate::checks::pr_of(slug.as_deref(), &b.name);
            let finished = crate::checks::finished(&pr, &b.sha);
            json!({
                "name": b.name,
                "remote_only": b.remote_only,
                "sha": b.sha,
                "short": b.sha.chars().take(8).collect::<String>(),
                "ahead": b.ahead,
                "behind": b.behind,
                "subject": b.subject,
                "author": b.author,
                "time": b.time,
                "current": b.current,
                "pushed": b.pushed,
                "has_remote": b.remote_only || exists(repo, &format!("refs/remotes/origin/{}", b.name)),
                "conflict": conflict.is_some(),
                "conflict_files": conflict.unwrap_or_default(),
                "can_merge": blocker.is_none(),
                "blocker": blocker,
                "check": check,
                "pr": pr,
                "finished": finished,
                "protected": protected(repo, &d, b.name.strip_prefix("origin/").unwrap_or(&b.name)),
            })
        })
        .collect();
    s["branches"] = json!(branches);
    s["test_command"] = json!(tests);
    s["targets"] = json!(targets(repo, &d));
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sh(dir: &Path, args: &[&str]) {
        let ok = Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(["-c", "user.name=T", "-c", "user.email=t@example.org", "-c", "commit.gpgsign=false"])
            .args(args)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .unwrap()
            .success();
        assert!(ok, "git {args:?}");
    }

    fn write(dir: &Path, file: &str, text: &str) {
        fs::write(dir.join(file), text).unwrap();
    }

    // The merges under test commit with the identity of the repository, and a CI container has none of its own
    fn identity(dir: &Path) {
        for (key, value) in [("user.name", "T"), ("user.email", "t@example.org"), ("commit.gpgsign", "false")] {
            sh(dir, &["config", key, value]);
        }
    }

    fn repo(name: &str) -> PathBuf {
        let dir = temp_dir(name);
        fs::create_dir_all(&dir).unwrap();
        sh(&dir, &["init", "-q", "-b", "main"]);
        identity(&dir);
        write(&dir, "a.txt", "one\n");
        sh(&dir, &["add", "."]);
        sh(&dir, &["commit", "-q", "-m", "first"]);
        dir
    }

    #[test]
    fn lists_only_the_unmerged_branches() {
        let r = repo("list");
        sh(&r, &["switch", "-q", "-c", "merged"]);
        sh(&r, &["switch", "-q", "main"]);
        sh(&r, &["switch", "-q", "-c", "feature"]);
        write(&r, "b.txt", "b\n");
        sh(&r, &["add", "."]);
        sh(&r, &["commit", "-q", "-m", "add b"]);
        sh(&r, &["switch", "-q", "main"]);
        assert_eq!(default_branch(&r).as_deref(), Some("main"));
        let list = unmerged(&r, "main");
        assert_eq!(list.len(), 1);
        assert_eq!((list[0].name.as_str(), list[0].ahead, list[0].behind, list[0].subject.as_str()), ("feature", 1, 0, "add b"));
        assert!(conflicts(&r, "main", "feature").is_ok());
        let _ = fs::remove_dir_all(r);
    }

    #[test]
    fn detects_a_conflict_and_refuses_it() {
        let r = repo("conflict");
        sh(&r, &["switch", "-q", "-c", "feature"]);
        write(&r, "a.txt", "feature\n");
        sh(&r, &["commit", "-q", "-am", "feature edit"]);
        sh(&r, &["switch", "-q", "main"]);
        write(&r, "a.txt", "main\n");
        sh(&r, &["commit", "-q", "-am", "main edit"]);
        assert_eq!(conflicts(&r, "main", "feature"), Err(vec!["a.txt".to_string()]));
        assert!(merge(&r, "main", "feature").unwrap_err().contains("conflict"));
        let _ = fs::remove_dir_all(r);
    }

    // The default branch is not the one checked out: the merge happens elsewhere and the checkout is left alone
    #[test]
    fn merges_without_touching_the_checkout() {
        let r = repo("merge");
        sh(&r, &["switch", "-q", "-c", "feature"]);
        write(&r, "b.txt", "b\n");
        sh(&r, &["add", "."]);
        sh(&r, &["commit", "-q", "-m", "add b"]);
        sh(&r, &["switch", "-q", "-c", "work"]);
        write(&r, "wip.txt", "unsaved work\n");
        let m = merge(&r, "main", "feature").unwrap();
        assert_ne!(m.before, m.after);
        assert_eq!(current_branch(&r).as_deref(), Some("work"));
        assert!(r.join("wip.txt").exists());
        assert!(out(&r, &["show", "main:b.txt"]).is_some());
        assert!(unmerged(&r, "main").iter().all(|b| b.name != "feature"));
        undo_merge(&r, "main", &m.before, &m.after).unwrap();
        assert_eq!(out(&r, &["rev-parse", "main"]).unwrap(), m.before);
        assert_eq!(git(&r, &["worktree", "list"]).1.lines().count(), 1);
        let _ = fs::remove_dir_all(r);
    }

    #[test]
    fn merges_in_place_when_the_default_is_checked_out_and_clean() {
        let r = repo("inplace");
        sh(&r, &["switch", "-q", "-c", "feature"]);
        write(&r, "b.txt", "b\n");
        sh(&r, &["add", "."]);
        sh(&r, &["commit", "-q", "-m", "add b"]);
        sh(&r, &["switch", "-q", "main"]);
        write(&r, "dirty.txt", "x\n");
        assert!(merge_blocker(&r, "main", "feature").unwrap().contains("uncommitted"));
        fs::remove_file(r.join("dirty.txt")).unwrap();
        assert!(merge(&r, "main", "feature").is_ok());
        assert!(r.join("b.txt").exists());
        let _ = fs::remove_dir_all(r);
    }

    #[test]
    fn finds_repositories_and_skips_dependencies() {
        let root = temp_dir("find");
        for p in ["one", "group/two", "node_modules/dep", ".hidden/x"] {
            fs::create_dir_all(root.join(p).join(".git")).unwrap();
        }
        let found = discover(std::slice::from_ref(&root), 3);
        let names: Vec<String> = found.iter().map(|p| p.strip_prefix(&root).unwrap().display().to_string()).collect();
        assert_eq!(names, vec!["group/two", "one"]);
        let _ = fs::remove_dir_all(root);
    }

    // A pull request merged on the forge and not pulled yet: its branch counts as merged, and a merge first catches the local branch up
    #[test]
    fn what_the_remote_merged_counts_and_a_merge_catches_up() {
        let remote = repo("remote");
        let local = temp_dir("clone");
        let ok = Command::new("git").args(["clone", "-q"]).arg(&remote).arg(&local).status().unwrap().success();
        assert!(ok);
        identity(&local);
        // on the remote: a branch merged into main, and another one that is not
        sh(&remote, &["switch", "-q", "-c", "done"]);
        write(&remote, "d.txt", "d\n");
        sh(&remote, &["add", "."]);
        sh(&remote, &["commit", "-q", "-m", "done"]);
        sh(&remote, &["switch", "-q", "-c", "open"]);
        write(&remote, "o.txt", "o\n");
        sh(&remote, &["add", "."]);
        sh(&remote, &["commit", "-q", "-m", "open"]);
        sh(&remote, &["switch", "-q", "main"]);
        sh(&remote, &["merge", "-q", "--no-ff", "-m", "merge done", "done"]);
        sh(&remote, &["switch", "-q", "--detach"]);
        sh(&local, &["fetch", "-q", "origin"]);
        sh(&local, &["remote", "set-head", "origin", "main"]);
        let names: Vec<String> = unmerged(&local, "main").into_iter().map(|b| b.name).collect();
        assert_eq!(names, vec!["origin/open"]);
        assert_eq!(base_ref(&local, "main"), "origin/main");
        let m = merge(&local, "main", "origin/open").unwrap();
        assert_ne!(m.before, m.after);
        // main now has what the remote had, plus the merge
        assert!(local.join("d.txt").exists() || out(&local, &["show", "main:d.txt"]).is_some());
        assert!(out(&local, &["show", "main:o.txt"]).is_some());
        let _ = fs::remove_dir_all(remote);
        let _ = fs::remove_dir_all(local);
    }

    // Local merges never pushed while the forge moved on: what the remote merged still counts as merged
    #[test]
    fn a_diverged_default_branch_still_sees_what_the_remote_merged() {
        let remote = repo("divremote");
        sh(&remote, &["switch", "-q", "-c", "done"]);
        write(&remote, "d.txt", "d\n");
        sh(&remote, &["add", "."]);
        sh(&remote, &["commit", "-q", "-m", "done"]);
        sh(&remote, &["switch", "-q", "main"]);
        let local = temp_dir("divclone");
        assert!(Command::new("git").args(["clone", "-q"]).arg(&remote).arg(&local).status().unwrap().success());
        identity(&local);
        write(&local, "l.txt", "l\n");
        sh(&local, &["add", "."]);
        sh(&local, &["commit", "-q", "-m", "local only"]);
        assert_eq!(diverged(&local, "main"), None);
        sh(&remote, &["merge", "-q", "--no-ff", "-m", "merge done", "done"]);
        assert_eq!(unmerged(&local, "main").len(), 1);
        assert!(fetch(&local));
        assert!(unmerged(&local, "main").is_empty());
        assert_eq!(diverged(&local, "main"), Some((1, 2)));
        // a branch deleted on the remote is forgotten by the next fetch
        sh(&remote, &["branch", "-q", "-D", "done"]);
        assert!(fetch(&local));
        assert!(!exists(&local, "refs/remotes/origin/done"));
        let _ = fs::remove_dir_all(remote);
        let _ = fs::remove_dir_all(local);
    }

    #[test]
    fn deletes_and_restores_a_branch_but_never_a_trunk() {
        let remote = repo("delremote");
        let local = temp_dir("delclone");
        assert!(Command::new("git").args(["clone", "-q"]).arg(&remote).arg(&local).status().unwrap().success());
        sh(&local, &["switch", "-q", "-c", "old"]);
        write(&local, "o.txt", "o\n");
        sh(&local, &["add", "."]);
        sh(&local, &["commit", "-q", "-m", "old"]);
        sh(&local, &["push", "-q", "origin", "old"]);
        sh(&local, &["switch", "-q", "main"]);
        // the remote is a non-bare repository with main checked out: pushing a delete of `old` is fine
        let d = delete_branch(&local, "main", "old", true, true).unwrap();
        assert!(!exists(&local, "refs/heads/old") && !exists(&remote, "refs/heads/old"));
        restore_branch(&local, &d.name, &d.sha, d.local, d.remote).unwrap();
        assert!(exists(&local, "refs/heads/old") && exists(&remote, "refs/heads/old"));
        assert!(delete_branch(&local, "main", "main", true, true).is_err());
        assert!(delete_branch(&local, "main", "old", false, false).is_err());
        let _ = fs::remove_dir_all(remote);
        let _ = fs::remove_dir_all(local);
    }

    #[test]
    fn the_graph_shows_the_fork_and_the_merge() {
        let r = repo("graph");
        sh(&r, &["switch", "-q", "-c", "feature"]);
        write(&r, "f.txt", "f\n");
        sh(&r, &["add", "."]);
        sh(&r, &["commit", "-q", "-m", "feature work"]);
        sh(&r, &["switch", "-q", "main"]);
        write(&r, "m.txt", "m\n");
        sh(&r, &["add", "."]);
        sh(&r, &["commit", "-q", "-m", "main work"]);
        let rows = graph(&r, "main", "feature", 20);
        let rows = rows.as_array().unwrap();
        let subjects: Vec<&str> = rows.iter().map(|x| x["subject"].as_str().unwrap()).collect();
        assert_eq!(subjects.len(), 3);
        assert!(subjects.contains(&"feature work") && subjects.contains(&"main work") && subjects.contains(&"first"));
        let feature = rows.iter().find(|x| x["subject"] == "feature work").unwrap();
        let main = rows.iter().find(|x| x["subject"] == "main work").unwrap();
        assert_ne!(feature["col"], main["col"], "the two tips sit in different lanes");
        assert_eq!(feature["own"], true);
        assert_eq!(main["own"], false);
        // the whole repository
        assert_eq!(graph(&r, "main", "", 20).as_array().unwrap().len(), 3);
        let _ = fs::remove_dir_all(r);
    }

    #[test]
    fn the_default_branch_can_be_chosen() {
        let r = repo("chosen");
        sh(&r, &["branch", "develop"]);
        assert_eq!(default_branch(&r).as_deref(), Some("main"));
        fs::write(r.join(".git/fili-branch-default"), "develop\n").unwrap();
        assert_eq!(default_branch(&r).as_deref(), Some("develop"));
        // a branch that does not exist is ignored
        fs::write(r.join(".git/fili-branch-default"), "nope\n").unwrap();
        assert_eq!(default_branch(&r).as_deref(), Some("main"));
        assert_eq!(targets(&r, "main"), vec!["main", "develop"]);
        let _ = fs::remove_dir_all(r);
    }

    #[test]
    fn github_slugs() {
        let r = repo("slug");
        sh(&r, &["remote", "add", "origin", "git@github.com:filigrane-os/fili-cal.git"]);
        assert_eq!(github_slug(&r).as_deref(), Some("filigrane-os/fili-cal"));
        sh(&r, &["remote", "set-url", "origin", "https://github.com/a/b"]);
        assert_eq!(github_slug(&r).as_deref(), Some("a/b"));
        let _ = fs::remove_dir_all(r);
    }
}
