// Window of Aiguillage (fili-branch): the git projects of this machine. Header (title, refresh, window buttons), sidebar (the
// favorite repositories, then the others, those with branches that wait first), the open repository's unmerged branches with their merge and tests state,
// a footer: the anatomy of every fili-* window (app-window.md of the filigrane-ui skill, Casier is the reference).
// Shortcuts: Ctrl+R refresh, Up / Down branch, Alt+Up / Alt+Down repository, Ctrl+D favorite, Return merge the selected branch, T run its tests,
// Ctrl+Z undo the last merge, Ctrl+W close.
import QtQuick
import QtQuick.Controls.Basic
import Fili.Branch
import Fili.UI

ApplicationWindow {
    id: win
    // The kit reads the theme through the application's object. Evaluated first: the tokens must be right from the first binding
    readonly property bool kitReady: { FiliHost.backend = Fili; return true; }
    FontLoader { id: fontText; source: "qrc:/qt/qml/Fili/Branch/fonts/Jost-Variable.ttf" }
    FontLoader { id: fontMono; source: "qrc:/qt/qml/Fili/Branch/fonts/JetBrainsMono-Variable.ttf" }
    FontLoader { id: fontIcons; source: "qrc:/qt/qml/Fili/Branch/fonts/FiliIcons.ttf" }
    width: 1040
    height: 680
    minimumWidth: 700
    minimumHeight: 420
    visible: true
    color: FiliTheme.background
    title: "Aiguillage"

    Branch { id: br }

    // ---- State ---------------------------------------------------------------------------------------------------
    readonly property var repos: JSON.parse(br.repos)
    readonly property var waiting: repos.filter(r => r.unmerged > 0)
    // The favorite repositories (their paths, kept between two launches) have their own section and are not listed twice
    property var favorites: loadFavorites()
    readonly property var starred: repos.filter(r => favorites.indexOf(r.path) >= 0)
    readonly property var otherWaiting: waiting.filter(r => favorites.indexOf(r.path) < 0)
    readonly property var otherUpToDate: repos.filter(r => r.unmerged === 0 && favorites.indexOf(r.path) < 0)
    function loadFavorites() {
        try {
            const list = JSON.parse(Fili.uiState("favorites") || "[]");
            return Array.isArray(list) ? list : [];
        } catch (e) {
            return [];
        }
    }
    function toggleFavorite(path) {
        // read again: another window may have changed the list
        const list = loadFavorites();
        const at = list.indexOf(path);
        if (at < 0)
            list.push(path);
        else
            list.splice(at, 1);
        Fili.setUiState("favorites", JSON.stringify(list));
        favorites = list;
    }
    readonly property var detail: JSON.parse(br.detail)
    property string repoPath: ""
    property string selectedName: ""
    property var pending: null
    property bool undoable: false
    property bool aboutOpen: false
    property bool showHeader: Fili.header()
    property bool showFooter: Fili.footer()
    property bool windowButtons: Fili.windowButtons()
    // The app waits for the user (attentionText says why): header and footer take the accent colour when the setting is on
    property bool attentionOn: Fili.attention()
    property string attentionText: ""
    readonly property bool attending: attentionOn && attentionText !== ""
    readonly property color onAccent: (0.299 * FiliTheme.accentColor.r + 0.587 * FiliTheme.accentColor.g + 0.114 * FiliTheme.accentColor.b) > 0.55 ? "#14181f" : "#ffffff"
    readonly property color tintSurface: FiliTheme.alpha(onAccent, 0.12)
    readonly property color tintHover: FiliTheme.alpha(onAccent, 0.2)
    function attend(text) { attentionText = text || Fili.tr("Needs your attention"); }
    onActiveChanged: if (active) { attentionText = ""; favorites = loadFavorites(); br.scan(); br.reload(); }
    readonly property bool headerShown: showHeader
    readonly property bool footerShown: showFooter || br.message !== "" || attending
    readonly property bool typing: confirm.visible || deleteDialog.visible
    readonly property var allBranches: detail.path === repoPath && detail.branches ? detail.branches : []
    // Branches whose pull request is over (merged or closed, the branch has not moved since) can be hidden: they wait for nothing
    // The tree: the commits of the selected branch and of the default branch (all branches when none is selected)
    property bool showGraph: Fili.uiState("graph") !== "false"
    property string graphText: "[]"
    readonly property var graphRows: JSON.parse(graphText)
    readonly property int graphLanes: graphRows.reduce((m, c) => Math.max(m, c.width), 1)
    function refreshGraph() {
        if (repoPath === "" || detail.path !== repoPath || !showGraph)
            return;
        const text = br.graph(repoPath, selectedName);
        if (text !== graphText)
            graphText = text;
    }
    onAllBranchesChanged: Qt.callLater(refreshGraph)
    onShowGraphChanged: Qt.callLater(refreshGraph)
    property bool hideFinished: Fili.uiState("hideFinished") !== "false"
    readonly property int finishedCount: allBranches.filter(b => b.finished).length
    readonly property var branches: hideFinished ? allBranches.filter(b => !b.finished) : allBranches
    readonly property var selected: branches.find(b => b.name === selectedName) || null
    readonly property string defaultBranch: detail.default || ""
    readonly property bool hasTests: !!detail.test_command

    function openRepo(path) {
        if (path === repoPath)
            return;
        repoPath = path;
        selectedName = "";
        br.openRepo(path);
        Fili.setUiState("repo", path);
        Qt.callLater(publishContext);
    }
    function refresh() { br.refresh(); }
    function askMerge(b) {
        if (!b || !b.can_merge)
            return;
        pending = b;
        confirm.begin();
    }
    function askDelete(b) {
        if (!b || b.protected)
            return;
        deleteDialog.begin(b);
    }
    function stepBranch(n) {
        if (branches.length === 0)
            return;
        const at = branches.findIndex(b => b.name === selectedName);
        selectedName = branches[Math.max(0, Math.min(branches.length - 1, at < 0 ? (n > 0 ? 0 : branches.length - 1) : at + n))].name;
    }
    function stepRepo(n) {
        const all = starred.concat(otherWaiting, otherUpToDate);
        if (all.length === 0)
            return;
        const at = all.findIndex(r => r.path === repoPath);
        openRepo(all[Math.max(0, Math.min(all.length - 1, at < 0 ? 0 : at + n))].path);
    }
    function quit() { Qt.quit(); }
    onSelectedNameChanged: { Qt.callLater(publishContext); Qt.callLater(refreshGraph); }
    onBranchesChanged: Qt.callLater(publishContext)
    Component.onDestruction: br.clearContext()
    // What the window shows, for the assistant and `fili-context`
    function publishContext() {
        const b = x => ({ name: x.name, ahead: x.ahead, behind: x.behind, subject: x.subject, conflict: x.conflict, can_merge: x.can_merge, tests: x.check ? x.check.state : "none" });
        br.publishContext(JSON.stringify({ repository: repoPath ? { path: repoPath, name: detail.name || "", default: defaultBranch, current: detail.current || "" } : null, branches: branches.map(b), selected: selected ? b(selected) : null, repositories: repos.length }));
    }
    Component.onCompleted: {
        br.scan();
        const start = br.startupOpen();
        const last = start !== "" ? start : Fili.uiState("repo");
        if (last !== "")
            openRepo(last);
    }
    // The first repository with something waiting is opened when none was open (or the one kept does not exist any more)
    onReposChanged: {
        if (repos.length === 0)
            return;
        if (repoPath === "" || !repos.some(r => r.path === repoPath)) {
            const first = waiting.length > 0 ? waiting[0] : repos[0];
            repoPath = "";
            openRepo(first.path);
        }
    }
    // Footer text: a merge that was done offers its undo
    Connections {
        target: br
        function onChanged() {
            win.undoable = br.lastMerge() !== "" && br.message !== "" && !br.failed;
            if (br.failed && br.message !== "" && !win.active)
                win.attend(br.message);
        }
    }
    // `fili-branch --shot FILE`: draws the window into a PNG and quits (documentation, tests without a screen)
    Timer {
        readonly property var args: Qt.application.arguments
        readonly property int at: args.indexOf("--shot")
        // `--shot FILE [MILLISECONDS]`: how long to wait before drawing (default 2.5 s)
        interval: at >= 0 && at + 2 < args.length && Number(args[at + 2]) > 0 ? Number(args[at + 2]) : 2500
        running: at >= 0 && at + 1 < args.length
        onTriggered: scene.grabToImage(r => { r.saveToFile(args[at + 1]); Qt.quit(); })
    }
    onClosing: close => {}
    Connections {
        target: Fili
        function onThemeChanged() {
            win.showHeader = Fili.header();
            win.showFooter = Fili.footer();
            win.attentionOn = Fili.attention();
        }
    }
    // The state of the repositories changes outside the window (commits, a push): a look from time to time, never when hidden
    Timer { interval: 12000; repeat: true; running: win.visible && win.active; onTriggered: br.reload() }
    Timer { interval: 60000; repeat: true; running: win.visible; onTriggered: br.scan() }
    Timer { interval: 8000; running: br.message !== "" && !br.failed && !win.undoable; onTriggered: br.clearMessage() }

    // ---- Commands: the menu of the fili-bar and the assistant (fili-branch ctl) ------------------------------------------
    readonly property var actions: ({
        "about": { on: () => true, run: () => win.aboutOpen = !win.aboutOpen },
        "refresh": { on: () => true, run: () => win.refresh() },
        "open": { on: () => true, run: rest => { win.openRepo(rest.trim()); br.scan(); win.raise(); } },
        "select": { on: () => true, run: rest => win.selectedName = rest.trim() },
        "next-branch": { on: () => !win.typing, run: () => win.stepBranch(1) },
        "previous-branch": { on: () => !win.typing, run: () => win.stepBranch(-1) },
        "next-repository": { on: () => !win.typing, run: () => win.stepRepo(1) },
        "previous-repository": { on: () => !win.typing, run: () => win.stepRepo(-1) },
        "merge": { on: () => !win.typing && win.selected !== null && win.selected.can_merge, run: () => win.askMerge(win.selected) },
        "delete-branch": { on: () => !win.typing && win.selected !== null && !win.selected.protected, run: () => win.askDelete(win.selected) },
        "toggle-graph": { on: () => true, run: () => { win.showGraph = !win.showGraph; Fili.setUiState("graph", win.showGraph ? "true" : "false"); } },
        "toggle-finished": { on: () => true, run: () => { win.hideFinished = !win.hideFinished; Fili.setUiState("hideFinished", win.hideFinished ? "true" : "false"); } },
        "run-tests": { on: () => !win.typing && win.selected !== null && win.hasTests, run: () => br.runTests(win.repoPath, win.selected.name) },
        "undo": { on: () => !win.typing && br.lastMerge() !== "", run: () => br.undoMerge() },
        "copy-branch": { on: () => win.selected !== null, run: () => Fili.copyText(win.selected.name) },
        "toggle-favorite": { on: () => !win.typing && win.repoPath !== "", run: () => win.toggleFavorite(win.repoPath) },
        "open-folder": { on: () => win.repoPath !== "", run: () => Fili.openPath(win.repoPath) },
        "settings": { on: () => true, run: () => Fili.openSettings() },
        "toggle-header": { on: () => true, run: () => win.showHeader = !win.showHeader },
        "toggle-footer": { on: () => true, run: () => win.showFooter = !win.showFooter },
        "attention": { on: () => true, run: () => win.attend("") },
        "attention-clear": { on: () => win.attentionText !== "", run: () => win.attentionText = "" },
        "debug": { on: () => true, run: () => debug.open = !debug.open },
        "toggle-window-buttons": { on: () => true, run: () => { win.windowButtons = !win.windowButtons; Fili.setWindowButtons(win.windowButtons); } },
        "window-actions": { on: () => win.windowButtons, run: () => windowPanel.visible ? windowPanel.close() : windowPanel.open() },
        "close": { on: () => true, run: () => win.quit() }
    })
    function runAction(name, rest) {
        const a = actions[name];
        if (!a)
            return { ok: false, error: "unknown action: " + name + " (fili-branch ctl actions lists them)" };
        if (!a.on())
            return { ok: false, error: "action disabled now: " + name };
        a.run(rest);
        return { ok: true };
    }
    function stateJson() {
        return { repository: repoPath, name: detail.name || "", default: defaultBranch, branches: branches.length, selected: selectedName, repositories: repos.length, waiting: waiting.length, busy: br.busy, confirming: confirm.visible };
    }
    Connections {
        target: Fili
        function onCommand(id, verb, arg) {
            let answer;
            if (verb === "action")
                answer = win.runAction(arg.split(" ")[0], arg.split(" ").slice(1).join(" "));
            else if (verb === "actions")
                answer = { ok: true, actions: Object.keys(win.actions).map(n => ({ name: n, enabled: win.actions[n].on() })) };
            else if (verb === "state")
                answer = Object.assign({ ok: true }, win.stateJson());
            else
                answer = { ok: false, error: "unknown command: " + verb };
            Fili.reply(id, JSON.stringify(answer));
        }
    }

    // ---- Shortcuts -----------------------------------------------------------------------------------------------
    Shortcut { sequence: "Ctrl+W"; onActivated: win.quit() }
    Shortcut { sequence: "Ctrl+Q"; onActivated: win.quit() }
    Shortcut { sequence: "Ctrl+R"; onActivated: win.runAction("refresh") }
    Shortcut { sequence: "F5"; onActivated: win.runAction("refresh") }
    Shortcut { sequence: "Down"; enabled: !win.typing; onActivated: win.runAction("next-branch") }
    Shortcut { sequence: "Up"; enabled: !win.typing; onActivated: win.runAction("previous-branch") }
    Shortcut { sequence: "Alt+Down"; enabled: !win.typing; onActivated: win.runAction("next-repository") }
    Shortcut { sequence: "Alt+Up"; enabled: !win.typing; onActivated: win.runAction("previous-repository") }
    Shortcut { sequence: "Return"; enabled: !win.typing && !win.aboutOpen; onActivated: win.runAction("merge") }
    Shortcut { sequence: "Ctrl+D"; enabled: !win.typing; onActivated: win.runAction("toggle-favorite") }
    Shortcut { sequence: "Delete"; enabled: !win.typing; onActivated: win.runAction("delete-branch") }
    Shortcut { sequence: "T"; enabled: !win.typing; onActivated: win.runAction("run-tests") }
    Shortcut { sequence: "Ctrl+Z"; enabled: !win.typing; onActivated: win.runAction("undo") }
    Shortcut { sequence: "Ctrl+C"; enabled: !win.typing; onActivated: win.runAction("copy-branch") }
    Shortcut { sequence: "Ctrl+Shift+L"; onActivated: win.runAction("debug") }
    Shortcut { sequence: "Ctrl+Shift+W"; enabled: win.windowButtons; onActivated: windowPanel.visible ? windowPanel.close() : windowPanel.open() }
    Shortcut { sequence: "Escape"; enabled: win.aboutOpen; onActivated: win.aboutOpen = false }

    // Everything that is drawn sits in one item, so that a picture of the window can be taken (--shot)
    Item {
        id: scene
        anchors.fill: parent
        Rectangle { anchors.fill: parent; color: FiliTheme.background; z: -1 }

        // ---- Header ---------------------------------------------------------------------------------------------------
        Rectangle {
            id: toolbar
            width: parent.width
            height: win.headerShown ? FiliTheme.toolbarHeight : 0
            visible: win.headerShown
            color: win.attending ? FiliTheme.accentColor : FiliTheme.background
            MouseArea { anchors.fill: parent; z: -1; enabled: win.attending; onClicked: win.attentionText = "" }
            Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: FiliTheme.borderWidth; color: FiliTheme.divider }
            Text {
                id: titleText
                anchors { left: parent.left; leftMargin: FiliTheme.margin; right: refreshButton.left; rightMargin: FiliTheme.space3; verticalCenter: parent.verticalCenter }
                text: win.detail.path === win.repoPath && win.detail.name ? win.detail.name : "Aiguillage"
                elide: Text.ElideRight
                font.family: FiliTheme.font
                font.pixelSize: FiliTheme.sizeTitle
                font.weight: FiliTheme.weightAccent
                color: win.attending ? win.onAccent : FiliTheme.text
            }
            // Window buttons at the far right: close, and the panel of window actions (niri only)
            Rectangle {
                id: closeButton
                visible: win.windowButtons
                anchors { right: parent.right; rightMargin: (toolbar.height - height) / 2; verticalCenter: parent.verticalCenter }
                width: 28
                height: 24
                radius: FiliTheme.radiusControl
                color: closeArea.pressed ? FiliTheme.danger : closeArea.containsMouse ? FiliTheme.alpha(FiliTheme.danger, 0.75) : "transparent"
                WindowGlyph { anchors.centerIn: parent; kind: "close"; width: 16; height: 16; color: closeArea.containsMouse ? "#ffffff" : win.attending ? win.onAccent : FiliTheme.text }
                MouseArea { id: closeArea; anchors.fill: parent; hoverEnabled: true; onClicked: win.quit() }
                Accessible.role: Accessible.Button
                Accessible.name: Fili.tr("Close window")
            }
            FiliWindowButton {
                id: windowButton
                visible: win.windowButtons
                panel: windowPanel
                anchors { right: closeButton.left; rightMargin: FiliTheme.space1; verticalCenter: parent.verticalCenter }
                ink: win.attending ? win.onAccent : FiliTheme.text
                hoverColor: win.attending ? win.tintHover : FiliTheme.hoverFill
            }
            FiliLiaButton {
                id: liaButton
                visible: Fili.liaAvailable()
                anchors { right: windowButton.visible ? windowButton.left : closeButton.visible ? closeButton.left : parent.right; rightMargin: windowButton.visible || closeButton.visible ? FiliTheme.space1 : FiliTheme.margin; verticalCenter: parent.verticalCenter }
                ink: win.attending ? win.onAccent : FiliTheme.text
            }
            FiliIconButton {
                id: refreshButton
                anchors { right: liaButton.visible ? liaButton.left : windowButton.visible ? windowButton.left : closeButton.visible ? closeButton.left : parent.right; rightMargin: liaButton.visible || windowButton.visible || closeButton.visible ? FiliTheme.space3 : FiliTheme.margin; verticalCenter: parent.verticalCenter }
                name: "refresh"
                tip: Fili.tr("Refresh")
                hint: "Ctrl+R"
                ink: win.attending ? win.onAccent : FiliTheme.text
                onClicked: win.refresh()
            }
        }

        // ---- Sidebar --------------------------------------------------------------------------------------------------
        FiliSidebar {
            id: side
            anchors { top: toolbar.bottom; bottom: debug.top; left: parent.left }
            width: FiliTheme.sidebarWidth
            FiliSidebarSection {
                title: Fili.tr("Favorites")
                count: win.starred.length > 0 ? String(win.starred.length) : ""
                visible: win.starred.length > 0
                Repeater {
                    model: win.starred
                    RepoRow {
                        required property var modelData
                        repo: modelData
                        current: modelData.path === win.repoPath
                        favorite: win.favorites.indexOf(modelData.path) >= 0
                        onPicked: win.openRepo(modelData.path)
                        onFavoriteToggled: win.toggleFavorite(modelData.path)
                    }
                }
            }
            FiliSidebarSection {
                title: Fili.tr("To merge")
                count: win.otherWaiting.length > 0 ? String(win.otherWaiting.length) : ""
                visible: win.otherWaiting.length > 0
                Repeater {
                    model: win.otherWaiting
                    RepoRow {
                        required property var modelData
                        repo: modelData
                        current: modelData.path === win.repoPath
                        favorite: win.favorites.indexOf(modelData.path) >= 0
                        onPicked: win.openRepo(modelData.path)
                        onFavoriteToggled: win.toggleFavorite(modelData.path)
                    }
                }
            }
            FiliSidebarSection {
                title: Fili.tr("Up to date")
                count: win.otherUpToDate.length > 0 ? String(win.otherUpToDate.length) : ""
                visible: win.otherUpToDate.length > 0
                folded: win.otherWaiting.length > 0 || win.starred.length > 0
                Repeater {
                    model: win.otherUpToDate
                    RepoRow {
                        required property var modelData
                        repo: modelData
                        current: modelData.path === win.repoPath
                        favorite: win.favorites.indexOf(modelData.path) >= 0
                        onPicked: win.openRepo(modelData.path)
                        onFavoriteToggled: win.toggleFavorite(modelData.path)
                    }
                }
            }
            Text {
                visible: win.repos.length === 0 && !br.busy
                x: FiliTheme.margin
                width: parent.width - 2 * FiliTheme.margin
                wrapMode: Text.Wrap
                text: Fili.tr("No git repository found. Settings… lists the folders searched.")
                font.family: FiliTheme.font
                font.pixelSize: FiliTheme.sizeSmall
                color: FiliTheme.muted
            }
        }

        // ---- Content: the branches of the open repository --------------------------------------------------------------
        Item {
            id: content
            anchors { top: toolbar.bottom; bottom: debug.top; left: side.right; right: parent.right }
            // What the repository is: where, the default branch, the branch the user is on
            Item {
                id: info
                visible: win.repoPath !== "" && win.detail.path === win.repoPath
                width: parent.width - (graphPanel.visible ? graphPanel.width : 0)
                height: visible ? (diverged.visible ? 70 : 52) : 0
                Column {
                    anchors { left: parent.left; leftMargin: FiliTheme.margin; right: parent.right; rightMargin: FiliTheme.margin; verticalCenter: parent.verticalCenter }
                    spacing: 2
                    Text {
                        width: parent.width - (finishedBox.visible ? finishedBox.width + FiliTheme.space3 : 0)
                        elide: Text.ElideMiddle
                        text: win.repoPath
                        font.family: FiliTheme.mono
                        font.pixelSize: FiliTheme.sizeSmall
                        color: FiliTheme.muted
                    }
                    Text {
                        width: parent.width
                        elide: Text.ElideRight
                        text: Fili.tr("Default branch %1").replace("%1", win.defaultBranch) + "  ·  " + Fili.tr("you are on %1").replace("%1", win.detail.current || "—") + (win.detail.dirty ? "  ·  " + Fili.tr("uncommitted changes") : "")
                        font.family: FiliTheme.font
                        font.pixelSize: FiliTheme.size
                        color: FiliTheme.textSecondary
                    }
                    Text {
                        id: diverged
                        visible: !!win.detail.diverged
                        width: parent.width
                        elide: Text.ElideRight
                        text: !win.detail.diverged ? "" : Fili.tr("%1 and origin have diverged: %2 to push, %3 to pull").replace("%1", win.defaultBranch).replace("%2", win.detail.diverged.push).replace("%3", win.detail.diverged.pull)
                        font.family: FiliTheme.font
                        font.pixelSize: FiliTheme.size
                        color: FiliTheme.warning
                    }
                }
                FiliCheckBox {
                    id: finishedBox
                    visible: win.finishedCount > 0
                    anchors { right: parent.right; rightMargin: FiliTheme.margin; top: parent.top; topMargin: 4 }
                    checked: win.hideFinished
                    label: Fili.tr("Hide branches whose PR is over (%1)").replace("%1", win.finishedCount)
                    onToggled: win.runAction("toggle-finished")
                }
                Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: FiliTheme.borderWidth; color: FiliTheme.divider }
            }
            ListView {
                id: list
                anchors { top: info.bottom; bottom: parent.bottom; left: parent.left; right: graphPanel.visible ? graphPanel.left : parent.right; rightMargin: scroll.width }
                clip: true
                model: win.branches
                boundsBehavior: Flickable.StopAtBounds
                KineticScroll {}
                delegate: BranchRow {
                    required property var modelData
                    width: list.width
                    branch: modelData
                    defaultBranch: win.defaultBranch
                    hasTests: win.hasTests
                    selected: modelData.name === win.selectedName
                    onPicked: win.selectedName = modelData.name
                    onMergeRequested: { win.selectedName = modelData.name; win.askMerge(modelData); }
                    onDeleteRequested: { win.selectedName = modelData.name; win.askDelete(modelData); }
                    onTestsRequested: { win.selectedName = modelData.name; br.runTests(win.repoPath, modelData.name); }
                }
            }
            FiliScrollBar { id: scroll; flick: list; anchors { top: info.bottom; bottom: parent.bottom; right: graphPanel.visible ? graphPanel.left : parent.right } }
            // ---- The tree, third panel ---------------------------------------------------------------------------
            Rectangle {
                id: graphPanel
                visible: win.showGraph && win.repoPath !== "" && content.width > 820
                anchors { top: parent.top; bottom: parent.bottom; right: parent.right }
                width: Math.min(420, Math.max(300, Math.round(content.width * 0.36)))
                color: FiliTheme.backgroundDeep
                Rectangle { anchors.left: parent.left; height: parent.height; width: FiliTheme.borderWidth; color: FiliTheme.divider }
                Item {
                    id: graphHead
                    width: parent.width
                    height: 52
                    Column {
                        anchors { left: parent.left; leftMargin: FiliTheme.margin; right: parent.right; rightMargin: FiliTheme.margin; verticalCenter: parent.verticalCenter }
                        spacing: 2
                        Text { width: parent.width; text: Fili.tr("Tree"); font.family: FiliTheme.font; font.pixelSize: FiliTheme.sizeSmall; font.weight: FiliTheme.weightAccent; font.capitalization: Font.AllUppercase; font.letterSpacing: 1; color: FiliTheme.muted }
                        Text { width: parent.width; elide: Text.ElideMiddle; text: win.selectedName !== "" ? win.selectedName + "  ↔  " + win.defaultBranch : Fili.tr("All branches"); font.family: FiliTheme.mono; font.pixelSize: FiliTheme.sizeList; color: FiliTheme.text }
                    }
                    Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: FiliTheme.borderWidth; color: FiliTheme.divider }
                }
                ListView {
                    id: graphList
                    anchors { top: graphHead.bottom; bottom: parent.bottom; left: parent.left; right: parent.right; rightMargin: graphScroll.width }
                    clip: true
                    model: win.graphRows
                    boundsBehavior: Flickable.StopAtBounds
                    KineticScroll {}
                    delegate: GraphRow {
                        required property var modelData
                        width: graphList.width
                        commit: modelData
                        lanes: win.graphLanes
                    }
                }
                FiliScrollBar { id: graphScroll; flick: graphList; anchors { top: graphHead.bottom; bottom: parent.bottom; right: parent.right } }
            }
            // Nothing to show: say why
            Text {
                anchors { centerIn: parent; verticalCenterOffset: 20; horizontalCenterOffset: graphPanel.visible ? -graphPanel.width / 2 : 0 }
                width: Math.min(parent.width - (graphPanel.visible ? graphPanel.width : 0) - 2 * FiliTheme.margin, 420)
                horizontalAlignment: Text.AlignHCenter
                wrapMode: Text.Wrap
                visible: win.branches.length === 0
                text: win.repoPath === "" ? Fili.tr("Choose a project") : win.detail.path !== win.repoPath ? "" : (win.finishedCount > 0 && win.hideFinished ? Fili.tr("Nothing waits: the other branches have a finished PR") : Fili.tr("Everything is merged into %1").replace("%1", win.defaultBranch))
                font.family: FiliTheme.font
                font.pixelSize: FiliTheme.sizeTitle
                color: FiliTheme.muted
            }
        }

        // Debug panel (View > Debug Logs): the log of the window above the footer, or at the bottom when it is hidden
        FiliDebugPanel {
            id: debug
            anchors { bottom: statusbar.top; left: parent.left; right: parent.right }
        }

        // ---- Footer ---------------------------------------------------------------------------------------------------
        Rectangle {
            id: statusbar
            anchors.bottom: parent.bottom
            width: parent.width
            height: win.footerShown ? FiliTheme.statusHeight : 0
            visible: win.footerShown
            // Recessed like Facteur's footer (app-window.md of the filigrane-ui skill)
            color: win.attending ? FiliTheme.accentColor : FiliTheme.backgroundDeep
            MouseArea { anchors.fill: parent; z: -1; enabled: win.attending; onClicked: win.attentionText = "" }
            Text {
                anchors { fill: parent; leftMargin: FiliTheme.space3; rightMargin: FiliTheme.space3; topMargin: 1 }
                z: 1
                visible: win.attending
                verticalAlignment: Text.AlignVCenter
                horizontalAlignment: Text.AlignHCenter
                elide: Text.ElideMiddle
                text: win.attentionText
                font.family: FiliTheme.font
                font.pixelSize: FiliTheme.sizeSmall
                font.weight: FiliTheme.weightAccent
                color: win.onAccent
            }
            Rectangle { width: parent.width; height: FiliTheme.borderWidth; color: FiliTheme.divider }
            // An error or a notice takes the bar (a merge offers its undo next to it)
            Text {
                anchors { left: parent.left; leftMargin: FiliTheme.space3; right: undoButton.visible ? undoButton.left : parent.right; rightMargin: FiliTheme.space3; top: parent.top; topMargin: 1; bottom: parent.bottom }
                visible: br.message !== "" && !win.attending
                verticalAlignment: Text.AlignVCenter
                horizontalAlignment: win.undoable ? Text.AlignLeft : Text.AlignHCenter
                elide: Text.ElideMiddle
                text: br.message
                font.family: FiliTheme.font
                font.pixelSize: FiliTheme.sizeSmall
                color: br.failed ? FiliTheme.danger : FiliTheme.textSecondary
                MouseArea { anchors.fill: parent; onClicked: br.clearMessage() }
            }
            FiliButton {
                id: undoButton
                visible: win.undoable && !win.attending
                anchors { right: parent.right; rightMargin: FiliTheme.space3; verticalCenter: parent.verticalCenter; verticalCenterOffset: 1 }
                label: Fili.tr("Undo")
                primary: true
                onClicked: br.undoMerge()
            }
            Text {
                anchors { left: parent.left; leftMargin: FiliTheme.margin; right: parent.horizontalCenter; top: parent.top; topMargin: 1; bottom: parent.bottom }
                visible: br.message === "" && !win.attending
                verticalAlignment: Text.AlignVCenter
                elide: Text.ElideRight
                text: br.busy ? Fili.tr("Looking at the projects…") : Fili.tr("%1 projects, %2 with branches to merge").replace("%1", win.repos.length).replace("%2", win.waiting.length)
                font.family: FiliTheme.font
                font.pixelSize: FiliTheme.sizeSmall
                color: FiliTheme.textSecondary
            }
            Text {
                anchors { right: parent.right; rightMargin: FiliTheme.margin; left: parent.horizontalCenter; top: parent.top; topMargin: 1; bottom: parent.bottom }
                visible: br.message === "" && !win.attending
                verticalAlignment: Text.AlignVCenter
                horizontalAlignment: Text.AlignRight
                elide: Text.ElideMiddle
                text: Fili.tr("Nothing is ever pushed")
                font.family: FiliTheme.font
                font.pixelSize: FiliTheme.sizeSmall
                color: FiliTheme.muted
            }
        }

        // ---- Merge confirmation -------------------------------------------------------------------------------------------
        FiliDialog {
            id: confirm
            readonly property var b: win.pending
            readonly property string tests: b && b.check ? b.check.state : "none"
            // Where the merge goes: the default branch, or another trunk of the repository (develop → main)
            property string target: ""
            property string blocker: ""
            readonly property var targets: (win.detail.targets || []).filter(x => !b || x !== b.name)
            function begin() { choose(win.defaultBranch); open(); }
            function choose(name) {
                target = name;
                blocker = b ? br.mergeBlocker(win.repoPath, b.name, name) : "";
            }
            title: b ? Fili.tr("Merge %1 into %2?").replace("%1", b.name).replace("%2", target) : ""
            confirmLabel: Fili.tr("Merge")
            confirmEnabled: target !== "" && blocker === ""
            cardWidth: 480
            onAccepted: if (b) br.merge(win.repoPath, b.name, target)
            Row {
                visible: confirm.targets.length > 1
                spacing: FiliTheme.space2
                Text { anchors.verticalCenter: parent.verticalCenter; text: Fili.tr("Into"); font.family: FiliTheme.font; font.pixelSize: FiliTheme.size; color: FiliTheme.textSecondary }
                Repeater {
                    model: confirm.targets
                    Rectangle {
                        id: chip
                        required property string modelData
                        readonly property bool on: confirm.target === modelData
                        width: chipText.implicitWidth + 2 * FiliTheme.space3
                        height: 24
                        radius: FiliTheme.radiusControl
                        color: on ? FiliTheme.selection : chipArea.containsMouse ? FiliTheme.hoverFill : "transparent"
                        border.width: FiliTheme.borderWidth
                        border.color: on ? FiliTheme.accentColor : FiliTheme.border
                        Text { id: chipText; anchors.centerIn: parent; text: chip.modelData; font.family: FiliTheme.mono; font.pixelSize: FiliTheme.sizeList; font.weight: chip.on ? FiliTheme.weightAccent : Font.Normal; color: FiliTheme.text }
                        MouseArea { id: chipArea; anchors.fill: parent; hoverEnabled: true; onClicked: confirm.choose(chip.modelData) }
                        Accessible.role: Accessible.RadioButton
                        Accessible.name: modelData
                        Accessible.checked: on
                    }
                }
            }
            Text {
                width: parent.width
                wrapMode: Text.Wrap
                text: confirm.b ? Fili.tr("The commits of this branch (%1) are added to %2 with a merge commit. Nothing is pushed, and Undo puts %2 back as it was.").replace("%1", confirm.b.ahead).replace(/%2/g, confirm.target) : ""
                font.family: FiliTheme.font
                font.pixelSize: FiliTheme.size
                color: FiliTheme.textSecondary
            }
            Text {
                width: parent.width
                wrapMode: Text.Wrap
                visible: confirm.blocker !== ""
                text: Fili.tr(confirm.blocker)
                font.family: FiliTheme.font
                font.pixelSize: FiliTheme.size
                font.weight: FiliTheme.weightAccent
                color: FiliTheme.danger
            }
            Text {
                width: parent.width
                wrapMode: Text.Wrap
                visible: confirm.tests !== "pass" && confirm.blocker === ""
                text: confirm.tests === "fail" ? Fili.tr("Its tests failed.") : confirm.tests === "pending" || confirm.tests === "running" ? Fili.tr("Its tests are still running.") : Fili.tr("Its tests have not been run.")
                font.family: FiliTheme.font
                font.pixelSize: FiliTheme.size
                font.weight: FiliTheme.weightAccent
                color: confirm.tests === "fail" ? FiliTheme.danger : FiliTheme.warning
            }
        }

        // ---- Branch deletion ----------------------------------------------------------------------------------------------
        FiliDialog {
            id: deleteDialog
            property var b: null
            property bool local: true
            property bool remote: false
            readonly property bool hasLocal: b !== null && !b.remote_only
            readonly property bool hasRemote: b !== null && b.has_remote
            function begin(branch) {
                b = branch;
                local = !branch.remote_only;
                // a finished pull request: the branch is of no use on the remote either
                remote = branch.remote_only || branch.finished;
                open();
            }
            title: b ? Fili.tr("Delete %1?").replace("%1", b.name) : ""
            confirmLabel: Fili.tr("Delete")
            confirmEnabled: (local && hasLocal) || remote
            cardWidth: 480
            onAccepted: if (b) br.deleteBranch(win.repoPath, b.name, local && hasLocal, remote)
            FiliCheckBox {
                visible: deleteDialog.hasLocal
                checked: deleteDialog.local
                label: Fili.tr("The branch on this machine")
                onToggled: deleteDialog.local = !deleteDialog.local
            }
            FiliCheckBox {
                visible: deleteDialog.hasRemote
                checked: deleteDialog.remote
                label: Fili.tr("The branch on origin (the server)")
                onToggled: deleteDialog.remote = !deleteDialog.remote
            }
            Text {
                width: parent.width
                wrapMode: Text.Wrap
                text: deleteDialog.b && deleteDialog.b.finished ? Fili.tr("Its pull request is over and the branch has not changed since. Undo brings it back.") : Fili.tr("This branch is not merged: its commits would be lost. Undo brings it back.")
                font.family: FiliTheme.font
                font.pixelSize: FiliTheme.size
                font.weight: deleteDialog.b && deleteDialog.b.finished ? Font.Normal : FiliTheme.weightAccent
                color: deleteDialog.b && deleteDialog.b.finished ? FiliTheme.textSecondary : FiliTheme.warning
            }
        }

        // ---- Window actions, About ------------------------------------------------------------------------------------
        FiliWindowPanel {
            id: windowPanel
            anchorRight: width - (toolbar.height - closeButton.height) / 2
            anchorTop: toolbar.height + 1
        }

        // About card: in front of the window, closed by Esc or a click outside
        Rectangle {
            id: about
            visible: win.aboutOpen
            anchors.fill: parent
            z: 300
            color: FiliTheme.alpha(FiliTheme.background, 0.6)
            focus: visible
            MouseArea { anchors.fill: parent; onClicked: win.aboutOpen = false }
            Rectangle {
                id: card
                anchors.centerIn: parent
                width: Math.min(440, parent.width - 2 * FiliTheme.margin)
                height: cardColumn.implicitHeight + 2 * FiliTheme.space6
                radius: FiliTheme.radiusWindow
                color: FiliTheme.surface
                border.width: FiliTheme.borderWidth
                border.color: FiliTheme.border
                MouseArea { anchors.fill: parent }
                Column {
                    id: cardColumn
                    anchors { left: parent.left; right: parent.right; top: parent.top; margins: FiliTheme.space6 }
                    spacing: FiliTheme.space2
                    Image {
                        anchors.horizontalCenter: parent.horizontalCenter
                        width: 72
                        height: 72
                        source: "qrc:/qt/qml/Fili/Branch/icons/fili-branch.svg"
                        sourceSize: Qt.size(144, 144)
                    }
                    Text {
                        anchors.horizontalCenter: parent.horizontalCenter
                        text: "Aiguillage"
                        font.family: FiliTheme.font
                        font.pixelSize: FiliTheme.sizeTitle + 4
                        font.weight: Font.Light
                        color: FiliTheme.text
                    }
                    Text {
                        width: parent.width
                        horizontalAlignment: Text.AlignHCenter
                        wrapMode: Text.Wrap
                        text: Fili.tr("The git projects of this machine, and what is not merged yet")
                        font.family: FiliTheme.font
                        font.pixelSize: FiliTheme.size
                        color: FiliTheme.textSecondary
                    }
                    Item { width: 1; height: FiliTheme.space2 }
                    Repeater {
                        model: win.aboutOpen ? JSON.parse(Fili.aboutRows()) : []
                        Row {
                            id: aboutRow
                            required property var modelData
                            width: cardColumn.width
                            spacing: FiliTheme.space3
                            Text { width: 120; horizontalAlignment: Text.AlignRight; text: aboutRow.modelData[0]; font.family: FiliTheme.font; font.pixelSize: FiliTheme.size; color: FiliTheme.muted }
                            Text { width: parent.width - 120 - FiliTheme.space3; text: aboutRow.modelData[1]; elide: Text.ElideMiddle; font.family: FiliTheme.font; font.pixelSize: FiliTheme.size; color: FiliTheme.text }
                        }
                    }
                }
            }
        }
    }
}
