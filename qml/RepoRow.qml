// A repository in the sidebar: its name, the branch it is on, a mark when the working tree has changes, and the number of
// branches that wait to be merged. A star (shown under the pointer, and always on a favorite) adds it to the favorites.
import QtQuick
import Fili.Branch
import Fili.UI

Item {
    id: row
    required property var repo
    property bool current: false
    property bool favorite: false
    signal picked()
    signal favoriteToggled()
    readonly property bool starShown: favorite || activeFocus || area.containsMouse || star.containsMouse

    width: parent ? parent.width : 0
    height: 40
    activeFocusOnTab: true
    Keys.onReturnPressed: row.picked()
    Rectangle {
        anchors { fill: parent; leftMargin: FiliTheme.space2; rightMargin: FiliTheme.space2; topMargin: 1; bottomMargin: 1 }
        radius: FiliTheme.radiusControl
        color: row.current ? FiliTheme.selection : area.containsMouse ? FiliTheme.hoverFill : "transparent"
    }
    Column {
        anchors { left: parent.left; leftMargin: FiliTheme.margin; right: row.starShown ? star.left : badge.left; rightMargin: FiliTheme.space2; verticalCenter: parent.verticalCenter }
        Text {
            width: parent.width
            text: row.repo.name
            elide: Text.ElideRight
            font.family: FiliTheme.font
            font.pixelSize: FiliTheme.sizeList
            font.weight: row.current ? FiliTheme.weightAccent : Font.Normal
            color: FiliTheme.text
        }
        Text {
            width: parent.width
            text: (row.repo.current || "?") + (row.repo.dirty ? "  ·  " + Fili.tr("changes") : "")
            elide: Text.ElideRight
            font.family: FiliTheme.font
            font.pixelSize: FiliTheme.sizeSmall
            color: row.repo.dirty ? FiliTheme.warning : FiliTheme.muted
        }
    }
    // The number of branches waiting
    Rectangle {
        id: badge
        visible: row.repo.unmerged > 0
        anchors { right: parent.right; rightMargin: FiliTheme.space3 + 2; verticalCenter: parent.verticalCenter }
        width: Math.max(20, count.implicitWidth + 12)
        height: 18
        radius: 9
        color: FiliTheme.accentColor
        Text {
            id: count
            anchors.centerIn: parent
            text: row.repo.unmerged
            font.family: FiliTheme.font
            font.pixelSize: FiliTheme.sizeSmall
            font.weight: FiliTheme.weightAccent
            color: (0.299 * FiliTheme.accentColor.r + 0.587 * FiliTheme.accentColor.g + 0.114 * FiliTheme.accentColor.b) > 0.55 ? "#14181f" : "#ffffff"
        }
    }
    MouseArea { id: area; anchors.fill: parent; hoverEnabled: true; onClicked: row.picked() }
    // After the row's MouseArea: a click on the star does not open the repository
    FiliIconButton {
        id: star
        visible: row.starShown
        anchors { right: badge.visible ? badge.left : parent.right; rightMargin: badge.visible ? FiliTheme.space1 : FiliTheme.space3; verticalCenter: parent.verticalCenter }
        name: "star"
        filled: row.favorite
        iconSize: 14
        tip: row.favorite ? Fili.tr("Remove from favorites") : Fili.tr("Add to favorites")
        onClicked: row.favoriteToggled()
    }
    Accessible.role: Accessible.Button
    Accessible.name: row.repo.name + (row.repo.unmerged > 0 ? ", " + row.repo.unmerged : "")
}
