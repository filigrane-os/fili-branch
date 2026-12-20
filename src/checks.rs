//! What is known about the tests of a commit, from two places: the checks of GitHub for a branch that is pushed (`gh api`, kept five
//! minutes), and the test command of the repository run here in a temporary worktree (kept until the commit changes: the result
//! belongs to the commit, so it is still true after a restart). Reading is instant (`status`); fetching and running are
//! slow and done by the caller in a thread (`fetch_ci`, `run_local`).
use std::{
    collections::HashSet,
    fs,
    io::Read,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{Mutex, OnceLock},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use serde_json::{Map, Value, json};

use crate::git;

fn state_dir() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_default();
    PathBuf::from(std::env::var("XDG_STATE_HOME").unwrap_or_else(|_| format!("{home}/.local/state"))).join("filigrane/fili-branch")
}

fn cache_dir() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_default();
    PathBuf::from(std::env::var("XDG_CACHE_HOME").unwrap_or_else(|_| format!("{home}/.cache"))).join("fili-branch")
}

fn file() -> PathBuf {
    state_dir().join("checks.json")
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

fn lock() -> &'static Mutex<()> {
    static L: OnceLock<Mutex<()>> = OnceLock::new();
    L.get_or_init(|| Mutex::new(()))
}

/// What is running now (not kept on disk: a killed program leaves nothing stale): `repo|sha`
fn running() -> &'static Mutex<HashSet<String>> {
    static R: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();
    R.get_or_init(|| Mutex::new(HashSet::new()))
}

fn key(repo: &Path, sha: &str) -> String {
    format!("{}|{sha}", repo.display())
}

fn read_all() -> Map<String, Value> {
    fs::read_to_string(file()).ok().and_then(|t| serde_json::from_str::<Map<String, Value>>(&t).ok()).unwrap_or_default()
}

fn store(k: &str, entry: Value) {
    let _guard = lock().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let mut all = read_all();
    all.insert(k.to_string(), entry);
    // the file stays small: the 400 newest results
    if all.len() > 400 {
        let mut by_age: Vec<(String, u64)> = all.iter().map(|(k, v)| (k.clone(), v["at"].as_u64().unwrap_or(0))).collect();
        by_age.sort_by_key(|(_, at)| *at);
        for (k, _) in by_age.into_iter().take(all.len() - 400) {
            all.remove(&k);
        }
    }
    let _ = fs::create_dir_all(state_dir());
    let tmp = file().with_extension("json.new");
    if fs::write(&tmp, Value::Object(all).to_string()).is_ok() {
        let _ = fs::rename(tmp, file());
    }
}

/// The test command of a repository: the one in `.git/fili-branch-test` (private to this clone) if any, else `make check`,
/// `make test` or `cargo test` by what the repository has
pub fn detect(repo: &Path) -> Option<String> {
    if let Ok(t) = fs::read_to_string(repo.join(".git/fili-branch-test")) {
        let t = t.trim();
        return (!t.is_empty() && t != "none").then(|| t.to_string());
    }
    if let Ok(make) = fs::read_to_string(repo.join("Makefile")) {
        for target in ["check", "test"] {
            if make.lines().any(|l| l.starts_with(&format!("{target}:"))) {
                return Some(format!("make {target}"));
            }
        }
    }
    repo.join("Cargo.toml").is_file().then(|| "cargo test".to_string())
}

/// `{state, source, at, detail}` for a commit; state is none, pending, running, pass or fail. Local results come first (the user
/// asked for them), then the checks of GitHub when the branch is pushed.
pub fn status(repo: &Path, slug: Option<&str>, sha: &str, pushed: bool) -> Value {
    let k = key(repo, sha);
    if running().lock().unwrap_or_else(std::sync::PoisonError::into_inner).contains(&k) {
        return json!({ "state": "running", "source": "local" });
    }
    // An owned copy of the file: the entry is moved out of it
    let mut all = read_all();
    if let Some(e) = all.remove(&k) {
        return e;
    }
    if pushed && slug.is_some()
        && let Some(e) = all.remove(&format!("ci|{sha}")) {
            return e;
        }
    json!({ "state": "none" })
}

/// Whether the checks of GitHub for this commit should be asked again (never asked, or the answer is old or still pending)
pub fn ci_stale(slug: Option<&str>, sha: &str, pushed: bool) -> bool {
    if slug.is_none() || !pushed {
        return false;
    }
    match read_all().get(&format!("ci|{sha}")) {
        None => true,
        Some(e) => {
            let age = now().saturating_sub(e["at"].as_u64().unwrap_or(0));
            let settled = matches!(e["state"].as_str(), Some("pass" | "fail"));
            age > if settled { 3600 } else { 60 }
        }
    }
}

/// Asks GitHub for the checks of a commit (needs `gh`, logged in) and keeps the answer
pub fn fetch_ci(slug: &str, sha: &str) {
    let o = Command::new("gh")
        .args(["api", &format!("repos/{slug}/commits/{sha}/check-runs?per_page=100"), "--jq", ".check_runs[] | .status + \":\" + (.conclusion // \"\")"])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output();
    let entry = match o {
        Ok(o) if o.status.success() => {
            let text = String::from_utf8_lossy(&o.stdout).into_owned();
            let (state, detail) = verdict(&text);
            json!({ "state": state, "source": "github", "at": now(), "detail": detail })
        }
        _ => json!({ "state": "none", "source": "github", "at": now() }),
    };
    store(&format!("ci|{sha}"), entry);
}

/// Asks GitHub for the pull requests of a repository (the last 100, all states) and keeps `{branch: {state, number, oid}}`
pub fn fetch_prs(slug: &str) {
    let o = Command::new("gh")
        .args(["pr", "list", "-R", slug, "--state", "all", "--limit", "100", "--json", "headRefName,headRefOid,state,number"])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output();
    let entry = match o {
        Ok(o) if o.status.success() => {
            let list: Vec<Value> = serde_json::from_slice(&o.stdout).unwrap_or_default();
            let mut map = Map::new();
            // the newest pull request of a branch name comes first and wins
            for pr in list {
                let name = pr["headRefName"].as_str().unwrap_or("").to_string();
                if !name.is_empty() && !map.contains_key(&name) {
                    map.insert(name, json!({ "state": pr["state"], "number": pr["number"], "oid": pr["headRefOid"] }));
                }
            }
            json!({ "at": now(), "map": map, "ok": true })
        }
        _ => json!({ "at": now(), "map": {}, "ok": false }),
    };
    store(&format!("prs|{slug}"), entry);
}

/// Whether the pull requests of a repository should be asked again (never, or older than `ttl` seconds)
pub fn prs_stale(slug: Option<&str>, ttl: u64) -> bool {
    let Some(slug) = slug else { return false };
    read_all().get(&format!("prs|{slug}")).is_none_or(|e| now().saturating_sub(e["at"].as_u64().unwrap_or(0)) > ttl)
}

/// The pull request of a branch (`origin/` stripped) as kept: `{state, number, oid}`, null when unknown
pub fn pr_of(slug: Option<&str>, branch: &str) -> Value {
    let Some(slug) = slug else { return Value::Null };
    let name = branch.strip_prefix("origin/").unwrap_or(branch);
    read_all().remove(&format!("prs|{slug}")).and_then(|mut e| e.get_mut("map").and_then(|m| m.get_mut(name)).map(Value::take)).unwrap_or(Value::Null)
}

/// The pull request is over (merged or closed) and the branch has not moved since: nothing is waiting on it any more
pub fn finished(pr: &Value, sha: &str) -> bool {
    matches!(pr["state"].as_str(), Some("MERGED" | "CLOSED")) && pr["oid"].as_str() == Some(sha)
}

/// The state of a list of `status:conclusion` lines (one per check run) and a sentence about it
pub fn verdict(lines: &str) -> (&'static str, String) {
    let runs: Vec<(&str, &str)> = lines.lines().filter_map(|l| l.split_once(':')).collect();
    if runs.is_empty() {
        return ("none", String::new());
    }
    let failed = runs.iter().filter(|(s, c)| *s == "completed" && matches!(*c, "failure" | "cancelled" | "timed_out" | "action_required" | "startup_failure")).count();
    let pending = runs.iter().filter(|(s, _)| *s != "completed").count();
    if failed > 0 {
        ("fail", format!("{failed} of {} checks failed", runs.len()))
    } else if pending > 0 {
        ("pending", format!("{pending} of {} checks still running", runs.len()))
    } else {
        ("pass", format!("{} checks passed", runs.len()))
    }
}

/// Runs the test command on a commit, in a temporary worktree (the checkout of the user is not touched), and keeps the result.
/// Blocks until it ends (twenty minutes at most); the build output of cargo is kept per repository so a second run is fast.
pub fn run_local(repo: &Path, sha: &str, command: &str) {
    let k = key(repo, sha);
    // The key stays in the set while the run lasts, and names the result afterwards
    if !running().lock().unwrap_or_else(std::sync::PoisonError::into_inner).insert(k.clone()) {
        return;
    }
    let started = now();
    let tmp = git::temp_dir("test");
    let tmp_s = tmp.display().to_string();
    let entry = match git::git(repo, &["worktree", "add", "--detach", &tmp_s, sha]) {
        (true, ..) => {
            let target = cache_dir().join("target").join(format!("{:x}", fnv(&repo.display().to_string())));
            let child = Command::new("sh")
                .arg("-c")
                .arg(format!("{command} 2>&1"))
                .current_dir(&tmp)
                .env("CARGO_TARGET_DIR", target)
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn();
            match child {
                Ok(mut c) => {
                    // read the output on the side so a full pipe never blocks the test, and keep the end of it
                    let mut pipe = c.stdout.take();
                    let reader = std::thread::spawn(move || {
                        let mut s = Vec::new();
                        if let Some(p) = pipe.as_mut() {
                            let _ = p.read_to_end(&mut s);
                        }
                        String::from_utf8_lossy(&s).into_owned()
                    });
                    let deadline = std::time::Instant::now() + Duration::from_mins(20);
                    let status = loop {
                        match c.try_wait() {
                            Ok(Some(s)) => break Some(s.success()),
                            Ok(None) if std::time::Instant::now() < deadline => std::thread::sleep(Duration::from_millis(300)),
                            _ => {
                                let _ = c.kill();
                                let _ = c.wait();
                                break None;
                            }
                        }
                    };
                    let output = reader.join().unwrap_or_default();
                    let tail: Vec<&str> = output.lines().rev().take(30).collect::<Vec<_>>().into_iter().rev().collect();
                    let detail = match status {
                        Some(true) => format!("`{command}` passed in {} s", now() - started),
                        Some(false) => format!("`{command}` failed\n{}", tail.join("\n")),
                        None => format!("`{command}` stopped after 20 minutes"),
                    };
                    json!({ "state": if status == Some(true) { "pass" } else { "fail" }, "source": "local", "at": now(), "detail": detail })
                }
                Err(e) => json!({ "state": "fail", "source": "local", "at": now(), "detail": e.to_string() }),
            }
        }
        (_, _, err) => json!({ "state": "fail", "source": "local", "at": now(), "detail": err }),
    };
    let _ = git::git(repo, &["worktree", "remove", "--force", &tmp_s]);
    let _ = fs::remove_dir_all(&tmp);
    let _ = git::git(repo, &["worktree", "prune"]);
    store(&k, entry);
    running().lock().unwrap_or_else(std::sync::PoisonError::into_inner).remove(&k);
}

fn fnv(s: &str) -> u64 {
    s.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verdicts() {
        assert_eq!(verdict("").0, "none");
        assert_eq!(verdict("completed:success\ncompleted:skipped").0, "pass");
        assert_eq!(verdict("completed:success\nin_progress:").0, "pending");
        assert_eq!(verdict("completed:failure\nin_progress:").0, "fail");
        assert_eq!(verdict("completed:success\ncompleted:cancelled").0, "fail");
    }

    #[test]
    fn a_finished_pull_request_needs_the_same_commit() {
        let merged = json!({ "state": "MERGED", "oid": "abc" });
        assert!(finished(&merged, "abc"));
        assert!(!finished(&merged, "def"), "commits were added after the merge");
        assert!(!finished(&json!({ "state": "OPEN", "oid": "abc" }), "abc"));
        assert!(!finished(&Value::Null, "abc"));
    }

    #[test]
    fn detects_the_test_command() {
        let d = git::temp_dir("detect");
        fs::create_dir_all(d.join(".git")).unwrap();
        assert_eq!(detect(&d), None);
        fs::write(d.join("Makefile"), "build:\n\tx\ntest:\n\ty\n").unwrap();
        assert_eq!(detect(&d).as_deref(), Some("make test"));
        fs::write(d.join("Makefile"), "check:\n\tx\ntest:\n\ty\n").unwrap();
        assert_eq!(detect(&d).as_deref(), Some("make check"));
        fs::write(d.join(".git/fili-branch-test"), "none\n").unwrap();
        assert_eq!(detect(&d), None);
        let _ = fs::remove_dir_all(d);
    }
}
