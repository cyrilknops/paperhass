import QtQuick

// Zon · Huis · Net · Batterij
Card {
    id: es
    // only what is set up in the house config (an old backend sends no "set": all)
    readonly property var items: (home.energy || []).filter(function (e) { return e.set !== false })
    visible: items.length > 0
    Row {
        anchors { fill: parent; leftMargin: 30; rightMargin: 30 }
        Repeater {
            model: es.items
            Item {
                width: (es.width - 60) / Math.max(1, es.items.length); height: es.height
                Row {
                    anchors.verticalCenter: parent.verticalCenter
                    spacing: 16
                    Icon { name: modelData.icon; size: 48; anchors.verticalCenter: parent.verticalCenter }
                    Column {
                        anchors.verticalCenter: parent.verticalCenter
                        Text { text: modelData.value; font.pixelSize: app.fontL; font.bold: true }
                        Text { text: modelData.label; font.pixelSize: app.fontXS; color: app.grey }
                    }
                }
            }
        }
    }
    MouseArea { z: -1; anchors.fill: parent; onClicked: app.page = "energie" }
}
