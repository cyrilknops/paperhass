import QtQuick 2.5
import "../Util.js" as U

// Modal panel for one light: brightness steps.
Item {
    id: p
    property string entity: ""
    property string title: ""
    visible: entity !== ""
    function open(id, name) { entity = id; title = name || "" }
    // classic mode: compact states; Thuis mode: the device from the home model
    readonly property var dev: entity ? app.findDevice(entity) : null
    readonly property var s: app.states[entity] || (dev ? { s: dev.on ? "on" : "off", n: dev.name, a: { brightness: dev.brightness ? dev.brightness * 2.55 : undefined } } : undefined)

    Rectangle { anchors.fill: parent; color: "white"; opacity: 0.85; MouseArea { anchors.fill: parent; onClicked: p.entity = "" } }
    Rectangle {
        anchors.centerIn: parent
        width: parent.width - 4 * app.pad
        height: col.implicitHeight + 4 * app.pad
        color: "white"; border.width: 4; border.color: app.ink; radius: 16
        MouseArea { anchors.fill: parent }
        Column {
            id: col
            x: 2 * app.pad; y: 2 * app.pad; width: parent.width - 4 * app.pad
            spacing: app.gap
            Text { text: p.title || U.name(p.entity, "", p.s); font.pixelSize: app.fontL; font.bold: true; width: parent.width; elide: Text.ElideRight }
            Text { text: U.display(p.entity, p.s); font.pixelSize: app.fontM }
            Flow {
                width: parent.width; spacing: app.gap
                Repeater {
                    model: [10, 25, 50, 75, 100]
                    Btn {
                        text: modelData + "%"
                        checked: !!(p.s && p.s.s === "on" && p.s.a && Math.round(p.s.a.brightness / 2.55) === modelData)
                        onClicked: app.call("light", "turn_on", { brightness_pct: modelData }, { entity_id: p.entity })
                    }
                }
            }
            Row {
                spacing: app.gap
                Btn { text: "Off"; onClicked: app.call("light", "turn_off", null, { entity_id: p.entity }) }
                Btn { text: "Close"; onClicked: p.entity = "" }
            }
        }
    }
}
