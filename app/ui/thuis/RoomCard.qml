import QtQuick 2.5

// "Je bent in Bureau": the room of your tracker, its radiator and its lights (Thuis room hero).
Card {
    id: rc
    readonly property var r: home.room || ({})
    readonly property var c: r.climate || null
    readonly property bool isRoom: r.kind === "room"
    inverted: true
    clip: true
    Item {
        id: top
        x: 28; y: 22; width: parent.width - 56; height: 140
        Icon { id: ri; y: 30; name: rc.isRoom ? (rc.r.icon || "mdi:door") : "mdi:map-marker-outline"; size: 56; color: "white" }
        Column {
            anchors { left: ri.right; leftMargin: 18; right: parent.right }
            Text { text: rc.r.title || "Je bent in"; font.pixelSize: app.fontXS; color: app.light }
            Text { width: parent.width; elide: Text.ElideRight; text: rc.isRoom ? rc.r.name : (rc.r.place || ""); font.pixelSize: app.fontL; font.bold: true; color: "white" }
            Text {
                text: rc.isRoom ? [rc.r.temp || "", rc.r.lights_on ? rc.r.lights_on + (rc.r.lights_on === 1 ? " lamp aan" : " lampen aan") : ""].filter(function (x) { return x }).join(" · ") : ""
                font.pixelSize: app.fontXS; color: app.light
            }
        }
    }
    Column {
        anchors { top: top.bottom; topMargin: 6; left: parent.left; leftMargin: 28; right: parent.right; rightMargin: 28 }
        spacing: 16
        // radiator stepper
        Row {
            visible: rc.c !== null && rc.c.target !== null && rc.c.target !== undefined
            spacing: 14
            Pill { dark: true; icon: "mdi:minus"; width: 84; onClicked: app.stepClimate(rc.c, -1) }
            Column {
                anchors.verticalCenter: parent.verticalCenter
                width: 150
                Text { width: parent.width; horizontalAlignment: Text.AlignHCenter; text: rc.c ? (rc.c.target_text || "") : ""; font.pixelSize: app.fontM; font.bold: true; color: "white" }
                Text { width: parent.width; horizontalAlignment: Text.AlignHCenter; text: rc.c ? rc.c.name : ""; font.pixelSize: app.fontXS; color: app.light }
            }
            Pill { dark: true; icon: "mdi:plus"; width: 84; onClicked: app.stepClimate(rc.c, 1) }
        }
        Row {
            width: parent.width
            spacing: 12
            Repeater {
                model: rc.isRoom ? (rc.r.chips || []).slice(0, 2) : []
                Pill {
                    dark: true; checked: modelData.on; icon: modelData.icon; text: modelData.name
                    fontSize: app.fontXS; height: 68; pad: 18
                    width: Math.min(implicitWidth, (parent.width - 12) / 2)
                    onClicked: app.toggle(modelData.entity)
                    onPressAndHold: if (modelData.domain === "light") lightPanel.open(modelData.entity, modelData.name)
                }
            }
        }
    }
    MouseArea {
        z: -1; anchors.fill: parent
        onClicked: if (rc.isRoom) app.openRoom(rc.r.area_id)
    }
}
