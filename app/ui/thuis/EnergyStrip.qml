import QtQuick 2.5

// Zon · Huis · Net · Batterij
Card {
    id: es
    Row {
        anchors { fill: parent; leftMargin: 30; rightMargin: 30 }
        Repeater {
            model: home.energy || []
            Item {
                width: (es.width - 60) / Math.max(1, (home.energy || []).length); height: es.height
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
