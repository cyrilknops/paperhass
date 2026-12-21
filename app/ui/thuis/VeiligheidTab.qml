import QtQuick

// Doors, garage door and front-door light.
Item {
    id: vt
    readonly property var v: home.veiligheid || ({})
    Column {
        anchors.fill: parent
        spacing: 26
        Row {
            spacing: 18
            Card {
                visible: !!vt.v.garage
                width: (vt.width - 18) / 2; height: 210
                inverted: !!(vt.v.garage && vt.v.garage.open)
                Row {
                    anchors { fill: parent; margins: 30 }
                    spacing: 26
                    Icon { name: vt.v.garage ? vt.v.garage.icon : "mdi:garage"; size: 90; color: vt.v.garage && vt.v.garage.open ? "white" : app.ink; anchors.verticalCenter: parent.verticalCenter }
                    Column {
                        anchors.verticalCenter: parent.verticalCenter
                        Text { text: vt.v.garage ? vt.v.garage.text : "–"; font.pixelSize: app.fontXL; font.bold: true; color: vt.v.garage && vt.v.garage.open ? "white" : app.ink }
                        Text { text: app.tr("garage"); font.pixelSize: app.fontS; color: vt.v.garage && vt.v.garage.open ? app.light : app.grey }
                    }
                }
            }
            Card {
                visible: !!vt.v.door_light
                width: (vt.width - 18) / 2; height: 210
                inverted: !!(vt.v.door_light && vt.v.door_light.on)
                Row {
                    anchors { fill: parent; margins: 30 }
                    spacing: 26
                    Icon { name: vt.v.door_light && vt.v.door_light.on ? "mdi:lightbulb" : "mdi:lightbulb-outline"; size: 90; color: vt.v.door_light && vt.v.door_light.on ? "white" : app.ink; anchors.verticalCenter: parent.verticalCenter }
                    Column {
                        anchors.verticalCenter: parent.verticalCenter
                        Text { text: app.tr(vt.v.door_light && vt.v.door_light.on ? "on" : "off"); font.pixelSize: app.fontXL; font.bold: true; color: vt.v.door_light && vt.v.door_light.on ? "white" : app.ink }
                        Text { text: app.tr("door_light_hint"); font.pixelSize: app.fontS; color: vt.v.door_light && vt.v.door_light.on ? app.light : app.grey }
                    }
                }
                MouseArea { anchors.fill: parent; onClicked: app.toggle(vt.v.door_light.entity) }
            }
        }
        Text { text: app.tr("doors"); font.pixelSize: app.fontM; font.bold: true }
        Flow {
            width: vt.width; spacing: 18
            Repeater {
                model: vt.v.doors || []
                Rectangle {
                    width: (vt.width - 4 * 18) / 5; height: 200; radius: 22
                    color: modelData.open ? app.ink : "white"; border.width: 2; border.color: modelData.ok ? app.ink : app.light
                    Column {
                        anchors.centerIn: parent; spacing: 8
                        Icon { anchors.horizontalCenter: parent.horizontalCenter; name: modelData.icon; size: 64; color: modelData.open ? "white" : app.ink }
                        Text { anchors.horizontalCenter: parent.horizontalCenter; text: modelData.name; font.pixelSize: app.fontS; font.bold: true; color: modelData.open ? "white" : app.ink }
                        Text { anchors.horizontalCenter: parent.horizontalCenter; text: modelData.text; font.pixelSize: app.fontXS; color: modelData.open ? app.light : app.grey }
                    }
                }
            }
        }
    }
}
