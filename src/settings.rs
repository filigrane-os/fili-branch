//! Settings of Aiguillage: the `[branch]` section of `~/.config/filigrane/fili-branch.toml` (optional, absent = the defaults).
//!
//! ```toml
//! [branch]
//! roots = ["~/Projects"]   # the folders searched for git repositories
//! depth = 3                # how many levels down
//! ```
use std::fs;

use crate::theme;

fn value(key: &str) -> Option<String> {
    let text = fs::read_to_string(theme::path()).ok()?;
    let mut in_section = false;
    for line in text.lines() {
        let line = line.split('#').next().unwrap_or("").trim();
        if let Some(name) = line.strip_prefix('[').and_then(|r| r.strip_suffix(']')) {
            in_section = name.trim() == "branch";
        } else if in_section && let Some((k, v)) = line.split_once('=') && k.trim() == key {
            return Some(v.trim().to_string());
        }
    }
    None
}

/// The file Settings… opens: created with the keys commented out the first time, so that there is something to edit
pub fn ensure_file() {
    let p = theme::path();
    if p.exists() {
        return;
    }
    if let Some(dir) = p.parent() {
        let _ = fs::create_dir_all(dir);
    }
    let _ = fs::write(&p, "[branch]\n# roots = [\"~/Projects\"]   # the folders searched for git repositories\n# depth = 3                # how many levels down\n");
}

/// The `roots` list, empty when absent
pub fn roots() -> Vec<String> {
    value("roots").map(|v| list(&v)).unwrap_or_default()
}

/// `["a", "b"]` -> a, b
fn list(v: &str) -> Vec<String> {
    v.trim().trim_start_matches('[').trim_end_matches(']').split(',').map(|s| s.trim().trim_matches('"').trim_matches('\'').to_string()).filter(|s| !s.is_empty()).collect()
}

pub fn depth() -> usize {
    value("depth").and_then(|v| v.parse().ok()).map_or(3, |d: usize| d.clamp(1, 6))
}

#[cfg(test)]
mod tests {
    #[test]
    fn parses_a_list() {
        assert_eq!(super::list("[\"~/Projects\", '/srv/git' ]"), vec!["~/Projects", "/srv/git"]);
        assert!(super::list("[]").is_empty());
    }
}
