import QtQuick
import "../Util.js" as U
import "../components"

CardFrame {
    id: g
    property var card
    title: card && card.title ? card.title : ""
    Grid {
        id: grid
        width: parent.width
        columns: card ? Math.min(card.columns, 3) : 3
        spacing: app.gap / 2
        Repeater {
            model: card ? card.rows : []
            Rectangle {
                readonly property var s: app.states[modelData.entity]
                width: (grid.width - (grid.columns - 1) * grid.spacing) / grid.columns
                height: app.target
                radius: 8
                color: U.tappable(modelData.entity) && app.on(modelData.entity, U.isOn(s)) ? app.light : "white"
                Column {
                    anchors.centerIn: parent
                    width: parent.width - app.gap
                    Text { width: parent.width; horizontalAlignment: Text.AlignHCenter; elide: Text.ElideRight
                           text: U.name(modelData.entity, modelData.name, parent.parent.s); font.pixelSize: app.fontS - 4; color: app.grey }
                    Text { width: parent.width; horizontalAlignment: Text.AlignHCenter; elide: Text.ElideRight
                           text: U.display(modelData.entity, parent.parent.s); font.pixelSize: app.fontS; font.bold: true }
                }
                MouseArea { anchors.fill: parent; enabled: U.tappable(modelData.entity); onClicked: app.toggle(modelData.entity) }
            }
        }
    }
}
