// fili-branch: Aiguillage, the git projects of this machine. Without arguments it opens the window (Qt Quick, like Casier); with a
// command it works without one: list, show, test, merge, undo (scripts and the assistant use them), ctl (commands to an open window).
use fili_ui as _;

// The cxx-qt bridge: its generated glue is unsafe by nature (cxx-qt-build accepts no attribute on the bridge itself, hence
// on the module); the hand-written code of the file has no unsafe block. The generated constructor returns a Box.
#[allow(unsafe_code, clippy::unnecessary_box_returns)]
mod bridge;
mod checks;
mod cli;
mod context;
mod ctl;
mod git;
mod i18n;
mod journal;
mod logs;
mod settings;
mod theme;
mod window;
// The FFI calls without a safe wrapper (libc, a Qt symbol): the only unsafe code outside the cxx-qt bridge
#[allow(unsafe_code)]
mod sys;

use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QString, QUrl};

/// The repository given on the command line, opened by the window at start (QML asks for it once it is loaded)
pub static OPEN: std::sync::OnceLock<String> = std::sync::OnceLock::new();

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("-V" | "--version") => {
            println!("fili-branch {}", env!("CARGO_PKG_VERSION"));
            return;
        }
        Some("-h" | "--help") => {
            println!(
                "fili-branch {}: Aiguillage, the git projects of the machine and their unmerged branches\n\nUsage: fili-branch [--no-header] [--no-footer] [REPO]   open the window\n       fili-branch list|show|test|merge|undo ...   (fili-branch help)\n       fili-branch ctl [--pid PID] action NAME [ARG] | state | actions",
                env!("CARGO_PKG_VERSION")
            );
            return;
        }
        Some("list" | "show" | "test" | "merge" | "undo" | "help") => {
            match cli::run(&args[1..]) {
                Ok(()) => return,
                Err(e) => {
                    eprintln!("fili-branch: {e}");
                    std::process::exit(1);
                }
            }
        }
        Some("ctl") => {
            match ctl::client(&args[2..]) {
                Ok(answer) => println!("{answer}"),
                Err(e) => {
                    eprintln!("fili-branch ctl: {e}");
                    std::process::exit(1);
                }
            }
            return;
        }
        _ => {}
    }
    // A repository to open (a folder given on the command line): the open window shows it, or the new one does
    if let Some(dir) = args.iter().skip(1).find(|a| !a.starts_with("--") && std::path::Path::new(a).join(".git").is_dir()) {
        let abs = std::fs::canonicalize(dir).map_or_else(|_| dir.clone(), |p| p.display().to_string());
        if let Some(pid) = ctl::windows().first()
            && ctl::client(&["--pid".to_string(), pid.to_string(), "action".to_string(), "open".to_string(), abs.clone()]).is_ok()
        {
            window::focus_pid(*pid);
            return;
        }
        let _ = OPEN.set(abs);
    }
    // One window: a second launch brings the open one to the front
    if let Some(pid) = ctl::windows().first()
        && window::focus_pid(*pid)
    {
        return;
    }
    logs::init("fili-branch", "filigrane-os/filigrane", env!("CARGO_PKG_VERSION"), theme::incidents_on());
    logs::capture_qt();
    let mut app = QGuiApplication::new();
    QGuiApplication::set_desktop_file_name(&QString::from("fili-branch"));
    let mut engine = QQmlApplicationEngine::new();
    if let Some(mut engine) = engine.as_mut() {
        // Development (`make run`): the QML is read from the source folders instead of the binary
        if let Ok(dir) = std::env::var("FILI_UI_QML") {
            engine.as_mut().add_import_path(&QString::from(&dir));
        }
        match std::env::var("FILI_QML_DIR") {
            Ok(dir) => engine.load(&QUrl::from(&format!("file://{dir}/Main.qml"))),
            Err(_) => engine.load(&QUrl::from("qrc:/qt/qml/Fili/Branch/qml/Main.qml")),
        }
    }
    if let Some(app) = app.as_mut() {
        let code = app.exec();
        context::clear();
        std::process::exit(code);
    }
}

#[cfg(test)]
mod tests {
    use std::{collections::HashMap, fs};

    fn read(rel: &str) -> String {
        fs::read_to_string(format!("{}/{rel}", env!("CARGO_MANIFEST_DIR"))).unwrap()
    }

    // A misspelled token does not fail at run time: the item just stays transparent
    #[test]
    fn every_theme_token_used_in_qml_is_defined() {
        let defined: Vec<String> = fs::read_to_string(env!("FILI_UI_THEME_QML")).unwrap()
            .lines()
            .filter_map(|l| l.trim().strip_prefix("readonly property "))
            .filter_map(|l| Some(l.split(':').next()?.split_whitespace().last()?.to_string()))
            .chain(["alpha".to_string()])
            .collect();
        for entry in fs::read_dir(format!("{}/qml", env!("CARGO_MANIFEST_DIR"))).unwrap() {
            let path = entry.unwrap().path();
            if path.file_name().is_some_and(|n| n == "FiliTheme.qml") {
                continue;
            }
            let text = fs::read_to_string(&path).unwrap();
            for (i, _) in text.match_indices("FiliTheme.") {
                let name: String = text[i + 10..].chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
                assert!(defined.contains(&name), "{}: FiliTheme.{name} is not defined", path.display());
            }
        }
    }

    // A function the QML calls on Fili or cas but that is not exposed (#[qinvokable]) is a run-time TypeError that no
    // other test sees: the button just does nothing
    #[test]
    fn every_function_called_by_the_qml_is_exposed() {
        let bridge = read("src/bridge.rs");
        let lines: Vec<&str> = bridge.lines().map(str::trim).collect();
        // name used from QML -> exposed or not, for every `fn` declared in the bridge's extern block
        let mut exposed: HashMap<String, bool> = HashMap::new();
        for (i, l) in lines.iter().enumerate() {
            // Declarations of the extern block end with ";" (the functions of the impl blocks end with "{")
            let Some(rest) = l.strip_prefix("fn ").filter(|_| l.ends_with(';')) else { continue };
            let rust_name = rest.split('(').next().unwrap_or("");
            let mut attrs = Vec::new();
            let mut j = i;
            while j > 0 && lines[j - 1].starts_with("#[") {
                j -= 1;
                attrs.push(lines[j]);
            }
            let cxx = attrs.iter().find_map(|a| a.strip_prefix("#[cxx_name = \"").and_then(|r| r.strip_suffix("\"]")));
            let camel = {
                let mut out = String::new();
                let mut up = false;
                for c in rust_name.chars() {
                    if c == '_' {
                        up = true;
                    } else if up {
                        out.extend(c.to_uppercase());
                        up = false;
                    } else {
                        out.push(c);
                    }
                }
                out
            };
            let ok = attrs.iter().any(|a| *a == "#[qinvokable]" || a.starts_with("#[qsignal"));
            exposed.insert(cxx.map_or(camel, String::from), ok);
        }
        for entry in fs::read_dir(format!("{}/qml", env!("CARGO_MANIFEST_DIR"))).unwrap() {
            let path = entry.unwrap().path();
            let text = fs::read_to_string(&path).unwrap();
            for obj in ["Fili.", "git."] {
                for (i, _) in text.match_indices(obj) {
                    let name: String = text[i + obj.len()..].chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
                    if text[i + obj.len() + name.len()..].starts_with('(')
                        && let Some(false) = exposed.get(&name) {
                            panic!("{}: {obj}{name}() is called but not exposed to QML (missing #[qinvokable])", path.display());
                        }
                }
            }
        }
    }

    // A singleton that is not registered in build.rs is "not defined" at run time, which no other test would notice
    #[test]
    fn every_qml_singleton_is_registered() {
        let build = read("build.rs");
        for entry in fs::read_dir(format!("{}/qml", env!("CARGO_MANIFEST_DIR"))).unwrap() {
            let path = entry.unwrap().path();
            if fs::read_to_string(&path).unwrap().contains("pragma Singleton") {
                let name = path.file_name().unwrap().to_string_lossy().into_owned();
                assert!(
                    build.contains(&format!("\"qml/{name}\").singleton(true)")),
                    "{name} is not registered as a singleton in build.rs"
                );
            }
        }
    }

    // A QML file that build.rs does not list is "type not found" at run time
    #[test]
    fn every_qml_file_is_listed_in_build_rs() {
        let build = read("build.rs");
        for entry in fs::read_dir(format!("{}/qml", env!("CARGO_MANIFEST_DIR"))).unwrap() {
            let name = entry.unwrap().file_name().to_string_lossy().into_owned();
            assert!(build.contains(&format!("\"qml/{name}\"")), "{name} is not listed in build.rs");
        }
    }
}
