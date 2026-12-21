import QtQuick
import "../Util.js" as U

// Tile and light cards: big square-ish tile. Tap toggles; hold a light for brightness.
Rectangle {
    id: t
    property var card
    readonly property string entity: card ? card.entity : ""
    readonly property var s: app.states[entity]
    readonly property bool on: app.on(entity, U.isOn(s))   // optimistic
    readonly property bool canTap: U.tappable(entity) && !U.unavailable(s)
    height: app.target * 1.5
    radius: 12
    border.width: 2
    border.color: app.ink
    color: canTap && on ? app.ink : "white"

    Column {
        anchors { left: parent.left; leftMargin: app.pad; right: parent.right; rightMargin: app.pad; verticalCenter: parent.verticalCenter }
        spacing: 6
        Text {
            width: parent.width; elide: Text.ElideRight
            text: U.name(t.entity, t.card ? t.card.name : "", t.s)
            font.pixelSize: app.fontM; font.bold: true
            color: t.canTap && t.on ? "white" : app.ink
        }
        Text {
            width: parent.width; elide: Text.ElideRight
            text: U.display(t.entity, t.s) + (U.domain(t.entity) === "light" && t.canTap ? "   (hold: dim)" : "")
            font.pixelSize: app.fontS
            color: t.canTap && t.on ? "white" : app.grey
        }
    }
    MouseArea {
        anchors.fill: parent
        enabled: t.canTap
        onClicked: app.toggle(t.entity)
        onPressAndHold: if (U.domain(t.entity) === "light") lightPanel.open(t.entity)
    }
}
