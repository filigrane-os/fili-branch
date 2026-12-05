//! The command line: what the window does, without it (scripts, the assistant). `fili-branch help` lists the commands.
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::{checks, git, journal, settings};

const HELP: &str = "Aiguillage: the git projects of this machine and their branches that are not merged yet

  fili-branch list [--json]                 the repositories and how many branches wait in each
  fili-branch show REPO [--json]            the unmerged branches of a repository, with conflicts and tests
  fili-branch test REPO BRANCH              run the tests of a branch (in a temporary worktree) and show the result
  fili-branch merge REPO BRANCH [--into B]  merge a branch into the default branch, or into B (--no-ff, nothing is pushed)
  fili-branch undo                          take the last merge back
  fili-branch ctl [--pid PID] action NAME | state | actions   drive the open window";

pub fn run(args: &[String]) -> Result<(), String> {
    let json_out = args.iter().any(|a| a == "--json");
    let into = args.iter().position(|a| a == "--into").and_then(|i| args.get(i + 1)).cloned();
    let rest: Vec<&String> = args.iter().skip(1).filter(|a| a.as_str() != "--json").filter(|a| Some(*a) != into.as_ref() && a.as_str() != "--into").collect();
    match args.first().map(String::as_str) {
        Some("list") => {
            let repos = scan();
            if json_out {
                println!("{}", Value::Array(repos));
            } else {
                for r in &repos {
                    println!("{:>3}  {}{}  ({} → {})", r["unmerged"], r["name"].as_str().unwrap_or(""), if r["dirty"] == true { " *" } else { "" }, r["current"].as_str().unwrap_or("?"), r["default"].as_str().unwrap_or("?"));
                }
            }
            Ok(())
        }
        Some("show") => {
            let repo = repo_arg(&rest)?;
            let d = git::detail(&repo);
            if json_out {
                println!("{d}");
                return Ok(());
            }
            println!("{} (default branch: {})", d["name"].as_str().unwrap_or(""), d["default"].as_str().unwrap_or("?"));
            if let Some(v) = d["diverged"].as_object() {
                println!("{} and origin have diverged: {} to push, {} to pull", d["default"].as_str().unwrap_or("?"), v["push"], v["pull"]);
            }
            for b in d["branches"].as_array().into_iter().flatten() {
                let merge = if b["conflict"] == true { "conflict" } else if b["can_merge"] == true { "mergeable" } else { "blocked" };
                println!("  {:<32} +{} -{}  {:<9} tests: {}  {}", b["name"].as_str().unwrap_or(""), b["ahead"], b["behind"], merge, b["check"]["state"].as_str().unwrap_or("none"), b["subject"].as_str().unwrap_or(""));
            }
            Ok(())
        }
        Some("test") => {
            let repo = repo_arg(&rest)?;
            let branch = rest.get(1).ok_or("usage: fili-branch test REPO BRANCH")?;
            let sha = git::git(&repo, &["rev-parse", "--verify", branch.as_str()]);
            if !sha.0 {
                return Err(format!("no branch {branch}"));
            }
            let cmd = checks::detect(&repo).ok_or("this repository has no test command (make check, make test, cargo test, or .git/fili-branch-test)")?;
            checks::run_local(&repo, &sha.1, &cmd);
            let slug = git::github_slug(&repo);
            let s = checks::status(&repo, slug.as_deref(), &sha.1, false);
            println!("{}", s["detail"].as_str().unwrap_or(""));
            if s["state"] == "pass" { Ok(()) } else { Err("tests failed".into()) }
        }
        Some("merge") => {
            let repo = repo_arg(&rest)?;
            let branch = rest.get(1).ok_or("usage: fili-branch merge REPO BRANCH")?;
            let default = into.or_else(|| git::default_branch(&repo)).ok_or("no default branch")?;
            let m = git::merge(&repo, &default, branch)?;
            journal::record(&repo.display().to_string(), &default, branch, &m.before, &m.after);
            println!("{branch} merged into {default}. `fili-branch undo` takes it back (nothing was pushed).");
            Ok(())
        }
        Some("undo") => {
            println!("{}", journal::undo()?);
            Ok(())
        }
        _ => {
            println!("{HELP}");
            Ok(())
        }
    }
}

fn repo_arg(rest: &[&String]) -> Result<PathBuf, String> {
    let p = rest.first().ok_or("give the repository (a path, or its name)")?;
    let path = Path::new(p.as_str());
    if path.join(".git").is_dir() {
        return path.canonicalize().map_err(|e| e.to_string());
    }
    // a name: the repository of that name among the discovered ones
    git::discover(&git::roots(), settings::depth()).into_iter().find(|r| r.file_name().is_some_and(|n| n == p.as_str())).ok_or_else(|| format!("no repository {p}"))
}

/// Every repository under the roots, summarised (computed in parallel: a git call per branch adds up)
pub fn scan() -> Vec<Value> {
    let repos = git::discover(&git::roots(), settings::depth());
    let handles: Vec<_> = repos.into_iter().map(|r| std::thread::spawn(move || git::summary(&r))).collect();
    let mut out: Vec<Value> = handles.into_iter().filter_map(|h| h.join().ok()).collect();
    out.sort_by(|a, b| {
        let key = |v: &Value| (std::cmp::Reverse(v["unmerged"].as_u64().unwrap_or(0) > 0), v["name"].as_str().unwrap_or("").to_lowercase());
        key(a).cmp(&key(b))
    });
    json!(out).as_array().cloned().unwrap_or_default()
}
