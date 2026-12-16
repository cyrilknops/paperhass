import QtQuick

// Vacuum robot: status, mode choice and rooms (Thuis ROBOT).
Card {
    id: rb
    readonly property var r: home.robot || null
    property string mode: r ? r.mode : "dweilen"
    onRChanged: if (r && !r.busy) mode = r.mode
    visible: r !== null
    height: col.implicitHeight + 56
    Column {
        id: col
        x: 28; y: 28; width: parent.width - 56
        spacing: 16
        Row {
            spacing: 16
            Icon { name: "mdi:robot-vacuum"; size: 48; anchors.verticalCenter: parent.verticalCenter }
            Text { text: rb.r ? rb.r.name : ""; font.pixelSize: app.fontM; font.bold: true; anchors.verticalCenter: parent.verticalCenter }
            Text { text: rb.r ? rb.r.status + (rb.r.battery ? " · " + rb.r.battery : "") : ""; font.pixelSize: app.fontXS; color: app.grey; anchors.verticalCenter: parent.verticalCenter }
        }
        Row {
            width: parent.width
            spacing: 12
            Repeater {
                model: rb.r ? rb.r.modes : []
                Pill { text: modelData.name; checked: rb.mode === modelData.key; fontSize: app.fontXS; pad: 12; height: 72
                       width: (parent.width - 12) / 2; onClicked: rb.mode = modelData.key }
            }
        }
        Flow {
            width: parent.width
            spacing: 12
            Repeater {
                model: rb.r ? rb.r.rooms : []
                Pill {
                    text: modelData.name; icon: modelData.icon; fontSize: app.fontXS; height: 72; pad: 20
                    enabled: rb.r && !rb.r.busy
                    onClicked: { app.send(40, { room: modelData.key, mode: rb.mode }); app.toast(rb.r.name + ": " + modelData.name.toLowerCase()) }
                }
            }
        }
    }
}
