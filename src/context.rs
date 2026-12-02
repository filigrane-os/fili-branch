//! What the window shows, for whoever asks (`fili-context`, Mod+Y: "this branch", "merge it" mean something to the assistant). The
//! file `$XDG_RUNTIME_DIR/fili/context/<pid>.json` is written, atomically, on each change of the repository or of the selected
//! branch and removed on exit (docs/api.md of the distribution).
use std::{fs, path::PathBuf};

use serde_json::{Value, json};

use crate::i18n;

fn path() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR")?).join("fili/context").join(format!("{}.json", std::process::id())))
}

/// `state` holds what the window knows: repository (path, name, default), branches (name, ahead, behind, conflict, tests),
/// selected (the branch the user pointed at, or null)
pub fn publish(state: &str) {
    let (Some(p), Ok(Value::Object(mut s))) = (path(), serde_json::from_str::<Value>(state)) else { return };
    s.insert("app".into(), json!("Aiguillage"));
    s.insert("pid".into(), json!(std::process::id()));
    s.insert(
        "about".into(),
        json!(i18n::tr("Aiguillage lists the git repositories of the machine and, for the open one (`repository`), the branches not merged into its default branch: ahead and behind counts, whether the merge would conflict, and the state of their tests. `selected` is the branch the user pointed at. Read and merge with `fili-branch` (list, show, test, merge, undo), not with the window.")),
    );
    if let Some(Value::Array(a)) = s.get_mut("branches") {
        a.truncate(60);
    }
    let text = Value::Object(s).to_string();
    if text.len() > 60_000 {
        return;
    }
    if let Some(dir) = p.parent() {
        let _ = fs::create_dir_all(dir);
    }
    let tmp = p.with_extension("json.new");
    if fs::write(&tmp, text).is_ok() {
        let _ = fs::rename(&tmp, &p);
    }
}

pub fn clear() {
    if let Some(p) = path() {
        let _ = fs::remove_file(p);
    }
}
