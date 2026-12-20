//! The last change made by Aiguillage (a merge or a deletion of a branch), kept so that `fili-branch undo` (and the Undo button) can
//! take it back: the default branch is put back where it was, a deleted branch is recreated at its commit. One step only: a
//! second change replaces the first, and an undo of a merge is refused once the branch has moved since.
use std::{fs, path::PathBuf};

use serde_json::{Value, json};

fn file() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_default();
    PathBuf::from(std::env::var("XDG_STATE_HOME").unwrap_or_else(|_| format!("{home}/.local/state"))).join("filigrane/fili-branch/last-merge.json")
}

fn write(v: &Value) {
    let f = file();
    if let Some(d) = f.parent() {
        let _ = fs::create_dir_all(d);
    }
    let _ = fs::write(f, v.to_string());
}

pub fn record(repo: &str, default: &str, branch: &str, before: &str, after: &str) {
    write(&json!({ "kind": "merge", "repo": repo, "default": default, "branch": branch, "before": before, "after": after }));
}

pub fn record_delete(repo: &str, d: &crate::git::Deleted) {
    write(&json!({ "kind": "delete", "repo": repo, "branch": d.name, "sha": d.sha, "local": d.local, "remote": d.remote }));
}

pub fn last() -> Option<Value> {
    serde_json::from_str(&fs::read_to_string(file()).ok()?).ok()
}

pub fn clear() {
    let _ = fs::remove_file(file());
}

/// Undoes the last change; the sentence says what was done
pub fn undo() -> Result<String, String> {
    let j = last().ok_or("nothing to undo")?;
    let s = |k: &str| j[k].as_str().unwrap_or("").to_string();
    let (repo, branch) = (s("repo"), s("branch"));
    let path = std::path::Path::new(&repo);
    let done = if j["kind"] == "delete" {
        crate::git::restore_branch(path, &branch, &s("sha"), j["local"] == true, j["remote"] == true)?;
        format!("{branch} of {repo} is back")
    } else {
        let default = s("default");
        crate::git::undo_merge(path, &default, &s("before"), &s("after"))?;
        format!("{default} of {repo} is back before the merge of {branch}")
    };
    clear();
    Ok(done)
}
