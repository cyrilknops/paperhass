import QtQuick
import "../Util.js" as U

// One entity line: name left, state right; tap toggles when possible.
Rectangle {
    id: r
    property string entity: ""
    property string override: ""
    readonly property var s: app.states[entity]
    readonly property bool canTap: U.tappable(entity) && !U.unavailable(s)
    width: parent ? parent.width : 400
    height: app.target * 0.8
    color: canTap && app.on(r.entity, U.isOn(s)) ? app.light : "white"
    radius: 8

    Text {
        anchors { left: parent.left; leftMargin: app.gap / 2; verticalCenter: parent.verticalCenter; right: val.left; rightMargin: app.gap }
        text: (r.canTap ? (app.on(r.entity, U.isOn(r.s)) ? "● " : "○ ") : "") + U.name(r.entity, r.override, r.s)
        font.pixelSize: app.fontS
        elide: Text.ElideRight
        color: app.ink
    }
    Text {
        id: val
        anchors { right: parent.right; rightMargin: app.gap / 2; verticalCenter: parent.verticalCenter }
        text: U.display(r.entity, r.s)
        font.pixelSize: app.fontS
        font.bold: true
        color: U.unavailable(r.s) ? app.grey : app.ink
    }
    MouseArea {
        anchors.fill: parent
        enabled: r.canTap
        onClicked: app.toggle(r.entity)
        onPressAndHold: if (U.domain(r.entity) === "light") lightPanel.open(r.entity)
    }
}
