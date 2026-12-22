import QtQuick
import "../components"

// Floors with room tiles: icon, name, temperature, lamps on. Tap opens the room.
Item {
    id: kt
    Pager {
        id: pager
        anchors.fill: parent
        contentHeight: col.height + 20
        Column {
            id: col
            width: pager.width - app.target - app.gap
            spacing: 30
            Repeater {
                model: home.floors || []
                Column {
                    width: col.width; spacing: 16
                    Row {
                        spacing: 14
                        Icon { name: modelData.floor_id === "upstairs" ? "mdi:home-floor-1" : modelData.floor_id === "basement" ? "mdi:home-floor-negative-1" : "mdi:home-floor-0"; size: 40 }
                        Text { text: modelData.name; font.pixelSize: app.fontM; font.bold: true; anchors.verticalCenter: parent.verticalCenter }
                    }
                    Flow {
                        width: col.width; spacing: 18
                        Repeater {
                            model: modelData.areas
                            Rectangle {
                                width: (col.width - 5 * 18) / 6; height: 200; radius: 22
                                color: modelData.lights_on > 0 ? app.ink : "white"
                                border.width: 2; border.color: app.ink
                                readonly property color fg: modelData.lights_on > 0 ? "white" : app.ink
                                Column {
                                    anchors.centerIn: parent; spacing: 8
                                    Icon { anchors.horizontalCenter: parent.horizontalCenter; name: modelData.icon; size: 64; color: parent.parent.fg }
                                    Text { anchors.horizontalCenter: parent.horizontalCenter; text: modelData.name; font.pixelSize: app.fontS; font.bold: true; color: parent.parent.fg }
                                    Text {
                                        anchors.horizontalCenter: parent.horizontalCenter
                                        text: [modelData.temp || "", modelData.lights_on > 0 ? modelData.lights_on + app.tr("n_on") : ""].filter(function (x) { return x }).join(" · ")
                                        font.pixelSize: app.fontXS; color: modelData.lights_on > 0 ? app.light : app.grey
                                    }
                                }
                                MouseArea { anchors.fill: parent; onClicked: app.openRoom(modelData.area_id) }
                            }
                        }
                    }
                }
            }
        }
    }
}
