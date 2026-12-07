import QtQuick 2.5
import "../Util.js" as U

// Sensor, gauge, entity and weather cards: name + big value.
Rectangle {
    id: c
    property var card
    readonly property string entity: card ? card.entity : ""
    readonly property var s: app.states[entity]
    height: col.implicitHeight + 2 * app.pad
    radius: 12
    border.width: 2
    border.color: app.ink
    Column {
        id: col
        x: app.pad; y: app.pad; width: parent.width - 2 * app.pad
        Text { width: parent.width; elide: Text.ElideRight; text: U.name(c.entity, c.card ? c.card.name : "", c.s); font.pixelSize: app.fontS; color: app.grey }
        Text {
            width: parent.width; elide: Text.ElideRight
            text: c.card && c.card.type === "weather" ? U.weather(c.s) : U.display(c.entity, c.s)
            font.pixelSize: app.fontL; font.bold: true
        }
    }
}
