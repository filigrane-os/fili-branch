// Objects exposed to QML (module Fili.Branch): Fili, the environment (live theme, translations, window management, like
// Casier's), and Branch, the repositories and their unmerged branches.
#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qml_singleton]
        #[qproperty(bool, light, READ, NOTIFY = theme_changed)]
        #[qproperty(QString, accent, READ, NOTIFY = theme_changed)]
        // Counts the changes of the settings files (fili-branch.toml, theme.toml): bindings that read it, and the
        // headless header (Main.qml, onThemeChanged), follow a change made while the window is open
        #[qproperty(i32, settings_rev, cxx_name = "settingsRev", READ, NOTIFY = theme_changed)]
        #[qproperty(bool, key_nav, cxx_name = "keyNav")]
        type Fili = super::FiliRust;

        #[qsignal]
        #[cxx_name = "themeChanged"]
        fn theme_changed(self: Pin<&mut Fili>);
        // Command of `fili-branch ctl` (the menu of the fili-bar, the assistant): number to reply with, verb, argument
        #[qsignal]
        fn command(self: Pin<&mut Fili>, id: i32, verb: &QString, arg: &QString);
        // Answer to a command (see Main.qml, onCommand)
        #[qinvokable]
        fn reply(self: &Fili, id: i32, answer: &QString);

        #[qinvokable]
        #[cxx_name = "themeJson"]
        fn theme_json(self: &Fili) -> QString;
        #[qinvokable]
        fn tr(self: &Fili, text: &QString) -> QString;
        #[qinvokable]
        #[cxx_name = "windowControl"]
        fn window_control(self: &Fili) -> bool;
        #[qinvokable]
        #[cxx_name = "windowState"]
        fn window_state(self: &Fili) -> QString;
        #[qinvokable]
        fn header(self: &Fili) -> bool;
        #[qinvokable]
        fn footer(self: &Fili) -> bool;
        #[qinvokable]
        fn attention(self: &Fili) -> bool;
        #[qinvokable]
        #[cxx_name = "windowButtons"]
        fn window_buttons(self: &Fili) -> bool;
        #[qinvokable]
        #[cxx_name = "setWindowButtons"]
        fn set_window_buttons(self: &Fili, on: bool);
        #[qinvokable]
        #[cxx_name = "windowAction"]
        fn window_action(self: &Fili, name: &QString) -> bool;
        // Small interface state kept between two launches, value as text, empty when absent
        #[qinvokable]
        #[cxx_name = "uiState"]
        fn ui_state(self: &Fili, key: &QString) -> QString;
        #[qinvokable]
        #[cxx_name = "setUiState"]
        fn set_ui_state(self: &Fili, key: &QString, value: &QString);
        // About card: rows [[label, value]] as JSON
        #[qinvokable]
        #[cxx_name = "aboutRows"]
        fn about_rows(self: &Fili) -> QString;
        #[qinvokable]
        #[cxx_name = "copyText"]
        fn copy_text(self: &Fili, text: &QString);
        // Debug panel (src/logs.rs): the log entries after number `since` as JSON {"seq": last number, "entries": [[level,
        // text], ...]} (level 0 debug, 1 info, 2 warning, 3 error), the file of the log, a way to empty the panel, the file
        // opened by its application, and "Ask Lia": records an incident and asks Lia to look at it (its id, "" on failure)
        #[qinvokable]
        fn logs(self: &Fili, since: i32) -> QString;
        #[qinvokable]
        #[cxx_name = "logFile"]
        fn log_file(self: &Fili) -> QString;
        #[qinvokable]
        #[cxx_name = "clearLogs"]
        fn clear_logs(self: &Fili);
        #[qinvokable]
        #[cxx_name = "openPath"]
        fn open_path(self: &Fili, path: &QString);
        // "Ask Lia" header button: `fili-ai here` shows the small field of Lia scoped to this application; the button
        // shows only where the assistant (`fili-ai-daemon`) is installed
        #[qinvokable]
        #[cxx_name = "askLia"]
        fn ask_lia(self: &Fili);
        #[qinvokable]
        #[cxx_name = "liaAvailable"]
        fn lia_available(self: &Fili) -> bool;
        #[qinvokable]
        #[cxx_name = "reportProblem"]
        fn report_problem(self: &Fili, text: &QString) -> QString;
        // Opens the options file in the default editor
        #[qinvokable]
        #[cxx_name = "openSettings"]
        fn open_settings(self: &Fili);
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        // The repositories of the sidebar as JSON: [{path, name, default, current, dirty, unmerged, github}]
        #[qproperty(QString, repos, READ, NOTIFY = changed)]
        // The repository that is open, with its unmerged branches: {path, name, default, branches: [{name, ahead, behind, subject,
        // author, time, conflict, can_merge, blocker, check: {state, detail}}], test_command}
        #[qproperty(QString, detail, READ, NOTIFY = changed)]
        // Result of the last action (the error or what was done), empty when there is none
        #[qproperty(QString, message, READ, NOTIFY = changed)]
        #[qproperty(bool, failed, READ, NOTIFY = changed)]
        // A scan or a merge is running
        #[qproperty(bool, busy, READ, NOTIFY = changed)]
        type Branch = super::BranchRust;

        #[qsignal]
        fn changed(self: Pin<&mut Branch>);

        // Looks for the repositories again (in a thread; `repos` changes when it is done)
        #[qinvokable]
        fn scan(self: Pin<&mut Branch>);
        // Opens a repository: its branches arrive in `detail`; the checks of GitHub are asked on the way
        #[qinvokable]
        #[cxx_name = "openRepo"]
        fn open_repo(self: Pin<&mut Branch>, path: &QString);
        // Reads the open repository again
        #[qinvokable]
        fn reload(self: Pin<&mut Branch>);
        // The user asked for a refresh: the open repository is fetched again, then everything is read
        #[qinvokable]
        fn refresh(self: Pin<&mut Branch>);
        // Merges a branch into `target` (a local branch of the repository)
        #[qinvokable]
        fn merge(self: Pin<&mut Branch>, path: &QString, branch: &QString, target: &QString);
        // Why a branch cannot be merged into `target` now: a sentence, empty when it can
        #[qinvokable]
        #[cxx_name = "mergeBlocker"]
        fn merge_blocker(self: &Branch, path: &QString, branch: &QString, target: &QString) -> QString;
        // The commit graph of a branch and the default branch (all branches when `branch` is empty) as JSON rows, see git::graph
        #[qinvokable]
        fn graph(self: &Branch, path: &QString, branch: &QString) -> QString;
        // Deletes a branch here and/or on origin; Undo brings it back
        #[qinvokable]
        #[cxx_name = "deleteBranch"]
        fn delete_branch(self: Pin<&mut Branch>, path: &QString, branch: &QString, local: bool, remote: bool);
        // Runs the tests of a branch here
        #[qinvokable]
        #[cxx_name = "runTests"]
        fn run_tests(self: Pin<&mut Branch>, path: &QString, branch: &QString);
        // Takes the last merge back
        #[qinvokable]
        #[cxx_name = "undoMerge"]
        fn undo_merge(self: Pin<&mut Branch>) -> bool;
        // The last merge as JSON {repo, default, branch, before, after}, empty when there is none
        #[qinvokable]
        #[cxx_name = "lastMerge"]
        fn last_merge(self: &Branch) -> QString;
        #[qinvokable]
        #[cxx_name = "clearMessage"]
        fn clear_message(self: Pin<&mut Branch>);
        // The repository given on the command line (`fili-branch DIR`), empty when none
        #[qinvokable]
        #[cxx_name = "startupOpen"]
        fn startup_open(self: &Branch) -> QString;
        #[qinvokable]
        #[cxx_name = "publishContext"]
        fn publish_context(self: &Branch, state: &QString);
        #[qinvokable]
        #[cxx_name = "clearContext"]
        fn clear_context(self: &Branch);
    }

    impl cxx_qt::Threading for Fili {}
    impl cxx_qt::Initialize for Fili {}
    impl cxx_qt::Threading for Branch {}
    impl cxx_qt::Initialize for Branch {}
}


use std::{
    collections::HashMap,
    path::PathBuf,
    pin::Pin,
    sync::{LazyLock, Mutex},
    time::{Duration, Instant},
};

use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::QString;

use crate::{checks, cli, git, i18n, journal, theme, window};

fn home() -> String {
    std::env::var("HOME").unwrap_or_default()
}

fn state_dir() -> PathBuf {
    PathBuf::from(std::env::var("XDG_STATE_HOME").unwrap_or_else(|_| format!("{}/.local/state", home()))).join("filigrane")
}

fn ui_file() -> PathBuf {
    state_dir().join("fili-branch-ui")
}

// `key=value` lines: reading of a key
fn ui_get(text: &str, key: &str) -> String {
    text.lines().find_map(|l| l.split_once('=').filter(|(k, _)| *k == key).map(|(_, v)| v.trim().to_string())).unwrap_or_default()
}

// The same text with the key set (or removed when the value is empty)
fn ui_set(text: &str, key: &str, value: &str) -> String {
    let clean = |s: &str| s.replace(['\n', '\r'], " ");
    let (key, value) = (clean(key).replace('=', "-"), clean(value));
    let mut lines: Vec<String> =
        text.lines().filter(|l| l.split_once('=').is_none_or(|(k, _)| k != key)).map(String::from).collect();
    if !value.trim().is_empty() {
        lines.push(format!("{key}={}", value.trim()));
    }
    lines.sort();
    if lines.is_empty() { String::new() } else { lines.join("\n") + "\n" }
}

fn ui_store(key: &str, value: &str) {
    let path = ui_file();
    let text = ui_set(&std::fs::read_to_string(&path).unwrap_or_default(), key, value);
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(path, text);
}

// State of fili-theme ("light" or "dark"), like FiliTheme.qml of the fili-shell
fn read_light() -> bool {
    std::fs::read_to_string(state_dir().join("theme")).is_ok_and(|t| t.trim() == "light")
}

fn read_accent() -> String {
    std::fs::read_to_string(state_dir().join("accent")).map_or_else(|_| "default".into(), |t| t.trim().to_string())
}

pub fn args() -> Vec<String> {
    std::env::args().skip(1).collect()
}

/// Waits for changes in a directory (inotify, blocked on read: nothing wakes up while nothing changes) and calls `then`
/// until it returns false.
fn watch_dir(dir: PathBuf, then: impl Fn() -> bool + Send + 'static) {
    std::thread::spawn(move || {
        let _ = std::fs::create_dir_all(&dir);
        let Some(mut events) = crate::sys::inotify(&dir, libc::IN_CLOSE_WRITE | libc::IN_MOVED_TO | libc::IN_CREATE) else {
            return;
        };
        let mut buf = [0u8; 4096];
        while matches!(std::io::Read::read(&mut events, &mut buf), Ok(n) if n > 0) && then() {}
    });
}

#[derive(Default)]
pub struct FiliRust {
    light: bool,
    accent: QString,
    settings_rev: i32,
    key_nav: bool,
}

impl cxx_qt::Initialize for qobject::Fili {
    fn initialize(mut self: Pin<&mut Self>) {
        self.as_mut().rust_mut().light = read_light();
        self.as_mut().rust_mut().accent = QString::from(&read_accent());
        // The settings directory (fili-branch.toml, theme.toml written by `fili-theme font|header` or by hand)
        let qt = self.qt_thread();
        if let Some(dir) = theme::path().parent() {
            watch_dir(dir.to_path_buf(), move || {
                qt.queue(|mut f| {
                    let rev = f.settings_rev.wrapping_add(1);
                    f.as_mut().rust_mut().settings_rev = rev;
                    f.as_mut().theme_changed();
                })
                .is_ok()
            });
        }
        // The state directory (light or dark, accent)
        let qt = self.qt_thread();
        watch_dir(state_dir(), move || {
            let (light, accent) = (read_light(), read_accent());
            qt.queue(move |mut f| {
                if f.light != light || f.accent.to_string() != accent {
                    f.as_mut().rust_mut().light = light;
                    f.as_mut().rust_mut().accent = QString::from(&accent);
                    f.as_mut().theme_changed();
                }
            })
            .is_ok()
        });
        // Commands from `fili-branch ctl`
        let qt = self.qt_thread();
        crate::ctl::serve(move |id, verb, arg| {
            let _ = qt.queue(move |mut f| f.as_mut().command(id, &QString::from(&verb), &QString::from(&arg)));
        });
    }
}

// QML invokables: cxx-qt exposes them as methods of the object, used or not
#[expect(clippy::unused_self)]
impl qobject::Fili {
    pub fn reply(&self, id: i32, answer: &QString) {
        crate::ctl::reply(id, &answer.to_string());
    }

    pub fn theme_json(&self) -> QString {
        QString::from(&theme::theme_json())
    }

    pub fn tr(&self, text: &QString) -> QString {
        QString::from(i18n::tr(&text.to_string()))
    }

    pub fn window_control(&self) -> bool {
        window::available()
    }

    pub fn window_state(&self) -> QString {
        QString::from(&window::state())
    }

    // Header of the window (toolbar): false = headless (settings and --no-header)
    pub fn header(&self) -> bool {
        theme::window_part("header", &args())
    }

    // Header and footer take the accent colour while the app needs the user (settings, --attention / --no-attention)
    pub fn attention(&self) -> bool {
        theme::window_part("attention", &args())
    }

    // Footer (status bar): false = hidden until it has something to say (settings and --no-footer)
    pub fn footer(&self) -> bool {
        theme::window_part("footer", &args())
    }

    pub fn window_buttons(&self) -> bool {
        ui_get(&std::fs::read_to_string(ui_file()).unwrap_or_default(), "window_buttons") != "0"
    }

    pub fn set_window_buttons(&self, on: bool) {
        ui_store("window_buttons", if on { "1" } else { "0" });
    }

    pub fn window_action(&self, name: &QString) -> bool {
        window::run(&name.to_string())
    }

    pub fn ui_state(&self, key: &QString) -> QString {
        QString::from(&ui_get(&std::fs::read_to_string(ui_file()).unwrap_or_default(), &key.to_string()))
    }

    pub fn set_ui_state(&self, key: &QString, value: &QString) {
        ui_store(&key.to_string(), &value.to_string());
    }

    pub fn about_rows(&self) -> QString {
        let version = option_env!("FILI_BRANCH_GIT").map(str::to_string).unwrap_or_else(|| env!("CARGO_PKG_VERSION").to_string());
        let roots: Vec<String> = git::roots().iter().map(|r| r.display().to_string()).collect();
        let rows = [
            (i18n::tr("Also known as"), "fili-branch".to_string()),
            (i18n::tr("Part of"), "Filigrane".to_string()),
            (i18n::tr("Version"), version),
            (i18n::tr("Projects searched in"), roots.join(", ")),
            (i18n::tr("Settings"), "~/.config/filigrane/fili-branch.toml".to_string()),
        ];
        let items: Vec<String> = rows.iter().map(|(k, v)| format!("[{},{}]", theme::json_str(k), theme::json_str(v))).collect();
        QString::from(&format!("[{}]", items.join(",")))
    }

    pub fn logs(&self, since: i32) -> QString {
        let (seq, entries) = crate::logs::since(u64::from(since.max(0).unsigned_abs()));
        QString::from(&serde_json::json!({ "seq": seq, "entries": entries }).to_string())
    }

    pub fn log_file(&self) -> QString {
        QString::from(&crate::logs::path().display().to_string())
    }

    pub fn clear_logs(&self) {
        crate::logs::clear();
    }

    pub fn open_path(&self, path: &QString) {
        let _ = std::process::Command::new("xdg-open")
            .arg(path.to_string())
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn();
    }

    pub fn ask_lia(&self) {
        let child = std::process::Command::new("fili-ai")
            .arg("here")
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn();
        if let Ok(mut child) = child {
            std::thread::spawn(move || child.wait());
        }
    }

    pub fn lia_available(&self) -> bool {
        std::env::var_os("PATH").is_some_and(|p| std::env::split_paths(&p).any(|d| d.join("fili-ai-daemon").is_file()))
    }

    pub fn report_problem(&self, text: &QString) -> QString {
        let said = text.to_string();
        let message = if said.trim().is_empty() { "Problem reported from the Debug panel".to_string() } else { said };
        QString::from(&crate::logs::incident("manual", &message, true).unwrap_or_default())
    }

    pub fn open_settings(&self) {
        crate::settings::ensure_file();
        let _ = std::process::Command::new("xdg-open")
            .arg(theme::path())
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn();
    }

    pub fn copy_text(&self, text: &QString) {
        use std::io::Write;
        if let Ok(mut c) = std::process::Command::new("wl-copy")
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            && let Some(mut stdin) = c.stdin.take()
        {
            let _ = stdin.write_all(text.to_string().as_bytes());
        }
    }
}

pub struct BranchRust {
    repos: QString,
    detail: QString,
    message: QString,
    failed: bool,
    busy: bool,
    // The open repository
    current: String,
}

// A repository is fetched at most once in this time (the sidebar is read again every minute)
const FETCH_EVERY: Duration = Duration::from_secs(600);

static FETCHED: LazyLock<Mutex<HashMap<PathBuf, Instant>>> = LazyLock::new(Default::default);

/// `git fetch` of the repositories not asked lately, a few at a time; true when one of them could be read
fn fetch_stale(repos: &[serde_json::Value]) -> bool {
    let due: Vec<PathBuf> = {
        let mut seen = FETCHED.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let due: Vec<PathBuf> = repos.iter().filter_map(|r| r["path"].as_str().map(PathBuf::from)).filter(|p| seen.get(p).is_none_or(|t| t.elapsed() >= FETCH_EVERY)).collect();
        seen.extend(due.iter().map(|p| (p.clone(), Instant::now())));
        due
    };
    let mut any = false;
    for group in due.chunks(8) {
        // Each thread owns its path
        let handles: Vec<_> = group.iter().cloned().map(|p| std::thread::spawn(move || git::fetch(&p))).collect();
        for h in handles {
            any |= h.join().unwrap_or(false);
        }
    }
    any
}

/// The next scan fetches this repository again (an explicit refresh)
fn forget_fetch(path: &str) {
    FETCHED.lock().unwrap_or_else(std::sync::PoisonError::into_inner).remove(std::path::Path::new(path));
}

impl Default for BranchRust {
    fn default() -> Self {
        BranchRust { repos: QString::from("[]"), detail: QString::from("{}"), message: QString::default(), failed: false, busy: false, current: String::new() }
    }
}

impl cxx_qt::Initialize for qobject::Branch {
    fn initialize(self: Pin<&mut Self>) {}
}

// QML invokables: cxx-qt exposes them as methods of the object, used or not
#[expect(clippy::unused_self)]
impl qobject::Branch {
    fn say(mut self: Pin<&mut Self>, text: &str, failed: bool) {
        self.as_mut().rust_mut().message = QString::from(text);
        self.as_mut().rust_mut().failed = failed;
        self.as_mut().changed();
    }

    fn set_busy(mut self: Pin<&mut Self>, on: bool) {
        if self.busy != on {
            self.as_mut().rust_mut().busy = on;
            self.as_mut().changed();
        }
    }

    pub fn scan(mut self: Pin<&mut Self>) {
        let qt = self.qt_thread();
        self.as_mut().set_busy(true);
        std::thread::spawn(move || {
            let show = |qt: &cxx_qt::CxxQtThread<qobject::Branch>, repos: &[serde_json::Value]| {
                // Serialising a slice of values cannot fail
                let json = serde_json::to_string(repos).unwrap_or_default();
                let _ = qt.queue(move |mut b| {
                    if b.repos.to_string() != json {
                        b.as_mut().rust_mut().repos = QString::from(&json);
                    }
                    b.as_mut().rust_mut().busy = false;
                    b.as_mut().changed();
                });
            };
            let mut repos = cli::scan();
            show(&qt, &repos);
            // Then what moved on the remotes, and a second answer if something did
            if fetch_stale(&repos) {
                repos = cli::scan();
                show(&qt, &repos);
                let _ = qt.queue(qobject::Branch::reload);
            }
            // The pull requests of the GitHub repositories that have branches waiting (every ten minutes at most): the branches whose
            // pull request is over stop counting, so a second answer follows
            let slugs: Vec<String> = repos.iter().filter(|r| r["unmerged"].as_u64().unwrap_or(0) + r["finished"].as_u64().unwrap_or(0) > 0).filter_map(|r| r["github"].as_str()).filter(|s| checks::prs_stale(Some(s), 600)).map(String::from).collect();
            if !slugs.is_empty() {
                let handles: Vec<_> = slugs.into_iter().map(|s| std::thread::spawn(move || checks::fetch_prs(&s))).collect();
                for h in handles {
                    let _ = h.join();
                }
                show(&qt, &cli::scan());
            }
        });
    }

    pub fn open_repo(mut self: Pin<&mut Self>, path: &QString) {
        self.as_mut().rust_mut().current = path.to_string();
        self.reload();
    }

    pub fn refresh(mut self: Pin<&mut Self>) {
        forget_fetch(&self.current);
        self.as_mut().scan();
        self.reload();
    }

    pub fn reload(self: Pin<&mut Self>) {
        // The worker thread owns its copy: the user may open another repository meanwhile
        let path = self.current.clone();
        if path.is_empty() {
            return;
        }
        let qt = self.qt_thread();
        std::thread::spawn(move || {
            let repo = std::path::PathBuf::from(&path);
            let show = |qt: &cxx_qt::CxxQtThread<qobject::Branch>, path: String, json: String| {
                let _ = qt.queue(move |mut b| {
                    // the user may have opened another repository meanwhile
                    if b.current == path && b.detail.to_string() != json {
                        b.as_mut().rust_mut().detail = QString::from(&json);
                        b.as_mut().changed();
                    }
                });
            };
            let d = git::detail(&repo);
            show(&qt, path.clone(), d.to_string());
            // The checks of GitHub for the branches that are pushed: asked after the first answer, they take a second each
            let slug = git::github_slug(&repo);
            if let Some(slug) = slug.as_deref().filter(|s| checks::prs_stale(Some(s), 300)) {
                checks::fetch_prs(slug);
                show(&qt, path.clone(), git::detail(&repo).to_string());
            }
            let stale: Vec<String> = d["branches"].as_array().into_iter().flatten().filter(|b| checks::ci_stale(slug.as_deref(), b["sha"].as_str().unwrap_or(""), b["pushed"] == true)).filter_map(|b| b["sha"].as_str().map(String::from)).collect();
            if let (Some(slug), false) = (slug, stale.is_empty()) {
                for sha in &stale {
                    checks::fetch_ci(&slug, sha);
                }
                show(&qt, path, git::detail(&repo).to_string());
            }
        });
    }

    pub fn graph(&self, path: &QString, branch: &QString) -> QString {
        let repo = std::path::PathBuf::from(path.to_string());
        let default = git::default_branch(&repo).unwrap_or_default();
        QString::from(&git::graph(&repo, &default, &branch.to_string(), 70).to_string())
    }

    pub fn merge_blocker(&self, path: &QString, branch: &QString, target: &QString) -> QString {
        let repo = std::path::PathBuf::from(path.to_string());
        QString::from(&git::merge_blocker(&repo, &target.to_string(), &branch.to_string()).unwrap_or_default())
    }

    pub fn merge(mut self: Pin<&mut Self>, path: &QString, branch: &QString, target: &QString) {
        let (path, branch, target) = (path.to_string(), branch.to_string(), target.to_string());
        let qt = self.qt_thread();
        self.as_mut().set_busy(true);
        std::thread::spawn(move || {
            let repo = std::path::PathBuf::from(&path);
            let result = git::merge(&repo, &target, &branch).map(|m| {
                journal::record(&path, &target, &branch, &m.before, &m.after);
                target
            });
            let _ = qt.queue(move |mut b| {
                b.as_mut().rust_mut().busy = false;
                match result {
                    Ok(default) => b.as_mut().say(&i18n::trf("%1 merged into %2 (nothing was pushed)", &[&branch, &default]), false),
                    Err(e) => b.as_mut().say(&e, true),
                }
                b.as_mut().scan();
                b.reload();
            });
        });
    }

    pub fn delete_branch(mut self: Pin<&mut Self>, path: &QString, branch: &QString, local: bool, remote: bool) {
        let (path, branch) = (path.to_string(), branch.to_string());
        let qt = self.qt_thread();
        self.as_mut().set_busy(true);
        std::thread::spawn(move || {
            let repo = std::path::PathBuf::from(&path);
            let result = match git::default_branch(&repo) {
                None => Err("no default branch".to_string()),
                Some(default) => git::delete_branch(&repo, &default, &branch, local, remote).inspect(|d| journal::record_delete(&path, d)),
            };
            let _ = qt.queue(move |mut b| {
                b.as_mut().rust_mut().busy = false;
                match result {
                    Ok(d) => b.as_mut().say(&i18n::trf("%1 deleted", &[&d.name]), false),
                    Err(e) => b.as_mut().say(&e, true),
                }
                b.as_mut().scan();
                b.reload();
            });
        });
    }

    pub fn run_tests(self: Pin<&mut Self>, path: &QString, branch: &QString) {
        let (path, branch) = (path.to_string(), branch.to_string());
        let qt = self.qt_thread();
        std::thread::spawn(move || {
            let repo = std::path::PathBuf::from(&path);
            let Some(command) = checks::detect(&repo) else {
                let _ = qt.queue(|b| b.say(i18n::tr("This repository has no test command (make check, make test, cargo test)"), true));
                return;
            };
            let (ok, sha, err) = git::git(&repo, &["rev-parse", "--verify", &branch]);
            if !ok {
                let _ = qt.queue(move |b| b.say(&err, true));
                return;
            }
            // the sidebar shows it running at once
            // A second handle and owned copies for the thread that runs the tests
            let slow = qt.clone();
            let started = std::thread::spawn({
                let (repo, sha, command) = (repo.clone(), sha.clone(), command.clone());
                move || checks::run_local(&repo, &sha, &command)
            });
            std::thread::sleep(std::time::Duration::from_millis(400));
            let _ = slow.queue(qobject::Branch::reload);
            let _ = started.join();
            let _ = qt.queue(qobject::Branch::reload);
        });
    }

    pub fn undo_merge(mut self: Pin<&mut Self>) -> bool {
        match journal::undo() {
            Ok(done) => {
                self.as_mut().say(&done, false);
                self.as_mut().scan();
                self.reload();
                true
            }
            Err(e) => {
                self.say(&e, true);
                false
            }
        }
    }

    pub fn last_merge(&self) -> QString {
        QString::from(&journal::last().map(|j| j.to_string()).unwrap_or_default())
    }

    pub fn startup_open(&self) -> QString {
        QString::from(crate::OPEN.get().map_or("", String::as_str))
    }

    pub fn clear_message(mut self: Pin<&mut Self>) {
        self.as_mut().rust_mut().message = QString::default();
        self.as_mut().rust_mut().failed = false;
        self.as_mut().changed();
    }

    pub fn publish_context(&self, state: &QString) {
        crate::context::publish(&state.to_string());
    }

    pub fn clear_context(&self) {
        crate::context::clear();
    }
}
