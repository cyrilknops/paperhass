import QtQuick 2.5
import "../components"

// One room: all devices (Thuis room sheet) and its climate.
Item {
    id: rs
    readonly property var area: app.findArea(app.roomId)
    Row {
        id: head
        spacing: 18
        Pill { icon: "mdi:arrow-left"; text: "Kamers"; onClicked: app.page = "kamers" }
        Icon { name: rs.area ? rs.area.icon : ""; size: 56; anchors.verticalCenter: parent.verticalCenter }
        Text { text: rs.area ? rs.area.name : ""; font.pixelSize: app.fontXL; font.bold: true; anchors.verticalCenter: parent.verticalCenter }
        Text { text: rs.area && rs.area.temp ? rs.area.temp : ""; font.pixelSize: app.fontM; color: app.grey; anchors.verticalCenter: parent.verticalCenter }
    }
    Pager {
        id: pager
        anchors { top: head.bottom; topMargin: 26; left: parent.left; right: parent.right; bottom: parent.bottom }
        contentHeight: col.height + 20
        Column {
            id: col
            width: pager.width - app.target - app.gap
            spacing: 24
            Grid {
                id: grid
                columns: 3; spacing: 18; width: parent.width
                Repeater {
                    model: rs.area ? rs.area.devices : []
                    DeviceTile { width: (grid.width - 2 * 18) / 3; d: modelData }
                }
            }
            Repeater {
                model: rs.area ? rs.area.climates : []
                ClimateRow { width: col.width; c: modelData }
            }
            Text { visible: rs.area && rs.area.devices.length === 0 && rs.area.climates.length === 0; text: "Geen toestellen in deze kamer"; font.pixelSize: app.fontS; color: app.grey }
        }
    }
}
