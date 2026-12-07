import QtQuick 2.5

// Snelknoppen (Thuis SNEL): scripts with "n toestellen aan".
Card {
    id: sg
    readonly property var list: home.snel || []
    height: col.implicitHeight + 56
    Column {
        id: col
        x: 28; y: 28; width: parent.width - 56
        spacing: 18
        Text { text: "Snelknoppen"; font.pixelSize: app.fontM; font.bold: true; color: app.ink }
        Grid {
            id: grid
            columns: 2; spacing: 14
            width: parent.width
            Repeater {
                model: sg.list
                Rectangle {
                    width: (grid.width - grid.spacing) / 2; height: 112
                    radius: 18; color: "white"; border.width: 2; border.color: modelData.active ? app.ink : app.light
                    Rectangle {
                        id: ib
                        x: 16; anchors.verticalCenter: parent.verticalCenter
                        width: 72; height: 72; radius: 16; color: modelData.active ? app.ink : app.light
                        Icon { anchors.centerIn: parent; name: modelData.icon; size: 42; color: modelData.active ? "white" : app.ink }
                    }
                    Column {
                        anchors { left: ib.right; leftMargin: 16; right: parent.right; rightMargin: 12; verticalCenter: parent.verticalCenter }
                        Text { width: parent.width; elide: Text.ElideRight; text: modelData.name; font.pixelSize: app.fontS; font.bold: true; color: app.ink }
                        Text { width: parent.width; elide: Text.ElideRight; text: modelData.sub; font.pixelSize: app.fontXS; color: app.grey }
                    }
                    MouseArea { anchors.fill: parent; onClicked: app.runScript(modelData.script, modelData.name) }
                }
            }
        }
    }
}
