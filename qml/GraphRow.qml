// One commit of the graph: the lanes of the tree on the left (lines that cross the row, the dot of the commit), then its subject
// with the branches and tags that point at it. A commit that only the selected branch holds is filled; shared history is hollow.
import QtQuick
import Fili.Branch
import Fili.UI

Item {
    id: row
    required property var commit
    // Width of the lanes of the whole graph, in columns
    property int lanes: 1
    readonly property int step: 14
    readonly property int rowHeight: 26
    readonly property var tones: ["#5f9fd6", "#d6a45f", "#7ac49a", "#c77ab8", "#d6786e", "#9a8fe0"]
    function tone(i) { return tones[i % tones.length]; }

    width: parent ? parent.width : 0
    height: rowHeight

    Canvas {
        id: canvas
        width: row.lanes * row.step + 8
        height: row.rowHeight
        onPaint: {
            const g = getContext("2d");
            g.reset();
            const x = c => 8 + c * row.step, mid = height / 2;
            g.lineWidth = 1.6;
            const line = (a, b, y0, y1, color) => {
                g.strokeStyle = color;
                g.beginPath();
                g.moveTo(x(a), y0);
                if (a === b) g.lineTo(x(b), y1);
                else g.bezierCurveTo(x(a), (y0 + y1) / 2, x(b), (y0 + y1) / 2, x(b), y1);
                g.stroke();
            };
            for (const e of row.commit.incoming)
                line(e[0], e[1], 0, mid, row.tone(e[0]));
            for (const e of row.commit.outgoing)
                line(e[0], e[1], mid, height, row.tone(e[1]));
            // the commit
            const cx = x(row.commit.col), color = row.tone(row.commit.col);
            g.beginPath();
            g.arc(cx, mid, row.commit.merge ? 3.2 : 4.2, 0, 2 * Math.PI);
            g.fillStyle = row.commit.own || row.commit.merge ? color : FiliTheme.background;
            g.fill();
            g.lineWidth = 1.8;
            g.strokeStyle = color;
            g.stroke();
        }
        Component.onCompleted: requestPaint()
        Connections { target: FiliTheme; function onLightChanged() { canvas.requestPaint(); } }
    }
    Row {
        anchors { left: canvas.right; leftMargin: FiliTheme.space2; right: parent.right; rightMargin: FiliTheme.space3; verticalCenter: parent.verticalCenter }
        spacing: FiliTheme.space2
        Repeater {
            model: row.commit.refs.slice(0, 3)
            Rectangle {
                required property string modelData
                height: 16
                width: Math.min(110, refText.implicitWidth + 10)
                radius: 8
                color: FiliTheme.alpha(row.tone(row.commit.col), 0.22)
                border.width: 1
                border.color: row.tone(row.commit.col)
                Text { id: refText; anchors { fill: parent; leftMargin: 5; rightMargin: 5 } verticalAlignment: Text.AlignVCenter; elide: Text.ElideMiddle; text: modelData; font.family: FiliTheme.mono; font.pixelSize: FiliTheme.sizeSmall - 1; color: FiliTheme.text }
            }
        }
        Text {
            width: parent.width - x
            anchors.verticalCenter: parent.verticalCenter
            elide: Text.ElideRight
            text: row.commit.subject
            font.family: FiliTheme.font
            font.pixelSize: FiliTheme.sizeSmall
            color: row.commit.own ? FiliTheme.text : FiliTheme.textSecondary
        }
    }
    Rectangle { anchors.fill: parent; z: -1; color: hover.containsMouse ? FiliTheme.hoverFill : "transparent" }
    MouseArea { id: hover; anchors.fill: parent; hoverEnabled: true; acceptedButtons: Qt.NoButton }
    Accessible.role: Accessible.ListItem
    Accessible.name: row.commit.short + " " + row.commit.subject
}
