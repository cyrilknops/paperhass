import QtQuick 2.5

// Status list: lampen aan · Garagepoort · Van het net · Mazout · Voordeur. Tap opens the page.
Card {
    id: fl
    readonly property var facts: home.facts || []
    height: col.implicitHeight
    Column {
        id: col
        width: parent.width
        Repeater {
            model: fl.facts
            Item {
                width: col.width; height: 92
                Rectangle { visible: index > 0; width: parent.width - 48; x: 24; height: 1; color: app.light }
                Icon { id: ic; x: 30; anchors.verticalCenter: parent.verticalCenter; name: modelData.icon; size: 44 }
                Column {
                    anchors { left: ic.right; leftMargin: 22; verticalCenter: parent.verticalCenter }
                    Text { text: modelData.value; font.pixelSize: app.fontL; font.bold: true; color: app.ink }
                    Text { text: modelData.label; font.pixelSize: app.fontXS; color: app.grey }
                }
                Rectangle {
                    visible: modelData.alert
                    anchors { right: parent.right; rightMargin: 30; verticalCenter: parent.verticalCenter }
                    width: 22; height: 22; radius: 11; color: app.ink
                }
                MouseArea { anchors.fill: parent; onClicked: app.page = modelData.nav }
            }
        }
    }
}
