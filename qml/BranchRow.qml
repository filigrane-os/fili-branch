// A branch that is not merged yet: its name and what it holds (commits ahead and behind, the last one), whether the merge would
// conflict, what is known of its tests, and the button that merges it into the default branch.
import QtQuick
import Fili.Branch
import Fili.UI

Item {
    id: row
    required property var branch
    property string defaultBranch: ""
    property bool hasTests: false
    property bool selected: false
    signal picked()
    signal mergeRequested()
    signal testsRequested()
    signal deleteRequested()

    readonly property string check: branch.check ? branch.check.state : "none"
    readonly property color passColor: "#4caf72"
    readonly property color checkColor: check === "pass" ? passColor : check === "fail" ? FiliTheme.danger : check === "pending" || check === "running" ? FiliTheme.warning : FiliTheme.muted
    readonly property string checkText: check === "pass" ? Fili.tr("Tests passed") : check === "fail" ? Fili.tr("Tests failed") : check === "running" ? Fili.tr("Running tests…") : check === "pending" ? Fili.tr("Checks running") : Fili.tr("No test result")
    // 2d, 3h: how long ago the last commit was made
    function age(t) {
        const s = Math.max(0, Date.now() / 1000 - t);
        if (s < 3600) return Math.max(1, Math.round(s / 60)) + " min";
        if (s < 86400) return Math.round(s / 3600) + " h";
        if (s < 86400 * 60) return Math.round(s / 86400) + " " + Fili.tr("d");
        return Math.round(s / 86400 / 30) + " " + Fili.tr("mo");
    }

    // The pull request of the branch: Merged / Closed / Open, with its number
    readonly property string prState: branch.pr && branch.pr.state ? branch.pr.state : ""
    readonly property string prText: prState === "MERGED" ? Fili.tr("PR #%1 merged").replace("%1", branch.pr.number) : prState === "CLOSED" ? Fili.tr("PR #%1 closed").replace("%1", branch.pr.number) : prState === "OPEN" ? Fili.tr("PR #%1 open").replace("%1", branch.pr.number) : ""

    width: parent ? parent.width : 0
    height: 64
    opacity: branch.finished ? 0.7 : 1
    Rectangle {
        anchors { fill: parent; leftMargin: FiliTheme.space2; rightMargin: FiliTheme.space2; topMargin: 1; bottomMargin: 1 }
        radius: FiliTheme.radiusControl
        color: row.selected ? FiliTheme.selection : area.containsMouse ? FiliTheme.hoverFill : "transparent"
    }
    MouseArea { id: area; anchors.fill: parent; hoverEnabled: true; onClicked: row.picked() }
    Rectangle { anchors { left: parent.left; leftMargin: FiliTheme.space2; right: parent.right; rightMargin: FiliTheme.space2; bottom: parent.bottom } height: FiliTheme.borderWidth; color: FiliTheme.divider }

    FiliIcon {
        id: glyph
        x: FiliTheme.margin
        anchors.verticalCenter: parent.verticalCenter
        name: "branch"
        size: 18
        color: row.branch.conflict ? FiliTheme.danger : FiliTheme.textSecondary
    }
    // What the branch is
    Column {
        anchors { left: glyph.right; leftMargin: FiliTheme.space3; right: actions.left; rightMargin: FiliTheme.space3; verticalCenter: parent.verticalCenter }
        spacing: 2
        Row {
            spacing: FiliTheme.space2
            width: parent.width
            Text {
                width: Math.min(implicitWidth, parent.width - counts.width - FiliTheme.space2)
                text: row.branch.name
                elide: Text.ElideMiddle
                font.family: FiliTheme.mono
                font.pixelSize: FiliTheme.size
                font.weight: FiliTheme.weightAccent
                color: FiliTheme.text
            }
            Text {
                id: counts
                anchors.verticalCenter: parent.verticalCenter
                text: "+" + row.branch.ahead + "  −" + row.branch.behind
                font.family: FiliTheme.mono
                font.pixelSize: FiliTheme.sizeSmall
                color: FiliTheme.muted
            }
        }
        Text {
            width: parent.width
            text: row.branch.subject + "  ·  " + row.branch.author + "  ·  " + row.age(row.branch.time)
            elide: Text.ElideRight
            font.family: FiliTheme.font
            font.pixelSize: FiliTheme.sizeSmall
            color: FiliTheme.textSecondary
        }
        // The state of the merge and of the tests, in words
        Row {
            spacing: FiliTheme.space3
            Row {
                spacing: FiliTheme.space1 + 2
                Rectangle { anchors.verticalCenter: parent.verticalCenter; width: 8; height: 8; radius: 4; color: row.checkColor }
                Text { text: row.checkText; font.family: FiliTheme.font; font.pixelSize: FiliTheme.sizeSmall; color: row.checkColor === FiliTheme.muted ? FiliTheme.muted : FiliTheme.textSecondary }
            }
            Text {
                visible: row.branch.conflict
                text: Fili.tr("Conflicts with %1").replace("%1", row.defaultBranch) + (row.branch.conflict_files.length > 0 ? " (" + row.branch.conflict_files.slice(0, 2).join(", ") + (row.branch.conflict_files.length > 2 ? "…" : "") + ")" : "")
                font.family: FiliTheme.font
                font.pixelSize: FiliTheme.sizeSmall
                color: FiliTheme.danger
            }
            Text {
                visible: !row.branch.conflict && !row.branch.can_merge && row.branch.blocker
                text: row.branch.blocker ? Fili.tr(row.branch.blocker) : ""
                font.family: FiliTheme.font
                font.pixelSize: FiliTheme.sizeSmall
                color: FiliTheme.warning
            }
            Text {
                visible: row.prText !== ""
                text: row.prText + (row.branch.finished || row.prState === "OPEN" ? "" : "  (" + Fili.tr("new commits since") + ")")
                font.family: FiliTheme.font
                font.pixelSize: FiliTheme.sizeSmall
                font.weight: FiliTheme.weightAccent
                color: row.prState === "MERGED" ? row.passColor : row.prState === "OPEN" ? FiliTheme.accentColor : FiliTheme.muted
            }
            Text {
                visible: row.branch.remote_only
                text: Fili.tr("Only on the remote")
                font.family: FiliTheme.font
                font.pixelSize: FiliTheme.sizeSmall
                color: FiliTheme.muted
            }
        }
    }
    Row {
        id: actions
        anchors { right: parent.right; rightMargin: FiliTheme.space4; verticalCenter: parent.verticalCenter }
        spacing: FiliTheme.space2
        FiliIconButton {
            visible: !row.branch.protected
            anchors.verticalCenter: parent.verticalCenter
            name: "trash-2"
            tip: Fili.tr("Delete branch…")
            hint: "Delete"
            onClicked: row.deleteRequested()
        }
        FiliButton {
            visible: row.hasTests && row.check !== "running"
            anchors.verticalCenter: parent.verticalCenter
            label: row.check === "pass" || row.check === "fail" ? Fili.tr("Run again") : Fili.tr("Run tests")
            iconName: "terminal"
            onClicked: row.testsRequested()
        }
        FiliButton {
            anchors.verticalCenter: parent.verticalCenter
            filled: true
            enabledState: row.branch.can_merge
            label: Fili.tr("Merge into %1").replace("%1", row.defaultBranch)
            iconName: "branch"
            onClicked: row.mergeRequested()
        }
    }
    Accessible.role: Accessible.ListItem
    Accessible.name: row.branch.name + ", " + row.checkText
}
