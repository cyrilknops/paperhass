import QtQuick
import "../Util.js" as U

Rectangle {
    id: b
    property var card
    readonly property string entity: card && card.entity ? card.entity : ""
    readonly property var s: entity ? app.states[entity] : null
    readonly property var act: card ? card.action : ({ kind: "none" })
    readonly property bool active: act.kind !== "none"
    height: app.target * 1.5
    radius: 12
    border.width: 2
    border.color: active ? app.ink : app.light
    color: entity && app.on(entity, U.isOn(s)) ? app.light : "white"

    Column {
        anchors.centerIn: parent
        width: parent.width - 2 * app.pad
        Text {
            width: parent.width; horizontalAlignment: Text.AlignHCenter; elide: Text.ElideRight
            text: U.name(b.entity, b.card ? b.card.name : "", b.s) || "Button"
            font.pixelSize: app.fontM; font.bold: true
        }
        Text {
            visible: b.entity !== "" && U.domain(b.entity) !== "scene" && U.domain(b.entity) !== "script"
            width: parent.width; horizontalAlignment: Text.AlignHCenter
            text: U.display(b.entity, b.s); font.pixelSize: app.fontS; color: app.grey
        }
    }
    MouseArea {
        anchors.fill: parent
        enabled: b.active
        onClicked: {
            if (b.act.kind === "toggle") app.toggle(b.entity)
            else if (b.act.kind === "call") app.call(b.act.domain, b.act.service, b.act.data, b.act.target)
        }
    }
}
