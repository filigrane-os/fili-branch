//! The last merge made by Aiguillage, kept so that `fili-branch undo` (and the Undo button) can put the default branch back where
//! it was. One step only: a second merge replaces the first, and an undo is refused once the branch has moved since.
use std::{fs, path::PathBuf};

use serde_json::{Value, json};

fn file() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_default();
    PathBuf::from(std::env::var("XDG_STATE_HOME").unwrap_or_else(|_| format!("{home}/.local/state"))).join("filigrane/fili-branch/last-merge.json")
}

pub fn record(repo: &str, default: &str, branch: &str, before: &str, after: &str) {
    let f = file();
    if let Some(d) = f.parent() {
        let _ = fs::create_dir_all(d);
    }
    let _ = fs::write(f, json!({ "repo": repo, "default": default, "branch": branch, "before": before, "after": after }).to_string());
}

pub fn last() -> Option<Value> {
    serde_json::from_str(&fs::read_to_string(file()).ok()?).ok()
}

pub fn clear() {
    let _ = fs::remove_file(file());
}

/// Undoes the last merge; the sentence says what was done
pub fn undo() -> Result<String, String> {
    let j = last().ok_or("nothing to undo")?;
    let s = |k: &str| j[k].as_str().unwrap_or("").to_string();
    let (repo, default, branch) = (s("repo"), s("default"), s("branch"));
    crate::git::undo_merge(std::path::Path::new(&repo), &default, &s("before"), &s("after"))?;
    clear();
    Ok(format!("{default} of {repo} is back before the merge of {branch}"))
}
