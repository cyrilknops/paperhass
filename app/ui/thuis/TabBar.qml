import QtQuick 2.5

// Thuis · Kamers · Klimaat · Energie · Veiligheid · Agenda, plus the connection status.
Item {
    id: tb
    height: 100
    readonly property var tabs: [["thuis", "Thuis", "mdi:home-variant-outline"], ["kamers", "Kamers", "mdi:floor-plan"],
        ["klimaat", "Klimaat", "mdi:thermometer"], ["energie", "Energie", "mdi:lightning-bolt-outline"],
        ["veiligheid", "Veiligheid", "mdi:shield-home-outline"], ["calendar", "Agenda", "mdi:calendar-month-outline"]]

    Rectangle {
        id: bar
        anchors { left: parent.left; verticalCenter: parent.verticalCenter }
        height: 100; radius: 50
        width: tabRow.implicitWidth + 16
        color: "white"; border.width: 2; border.color: app.light
        Row {
            id: tabRow
            anchors.centerIn: parent
            spacing: 4
            Repeater {
                model: tb.tabs
                Pill {
                    height: 84
                    text: modelData[1]; icon: modelData[2]
                    checked: app.page === modelData[0] || (modelData[0] === "kamers" && app.page === "room") || (modelData[0] === "calendar" && app.page === "event")
                    border.width: checked ? 2 : 0
                    onClicked: app.page = modelData[0]
                }
            }
        }
    }
    Row {
        anchors { right: parent.right; verticalCenter: parent.verticalCenter }
        spacing: 12
        Icon {
            name: app.status.state === "connected" ? "mdi:wifi" : "mdi:wifi-off"; size: 34
            color: app.status.state === "connected" ? app.ink : app.grey
            anchors.verticalCenter: parent.verticalCenter
        }
        Text {
            anchors.verticalCenter: parent.verticalCenter
            font.pixelSize: app.fontXS; color: app.grey
            text: app.status.state === "connected" ? "Bijgewerkt " + app.ago(app.status.last_update)
                : app.status.state === "error" ? "Fout: " + (app.status.message || "") : app.status.state === "no_config" ? "Geen configuratie" : "Verbinden…"
            width: Math.min(implicitWidth, 420); elide: Text.ElideRight
        }
    }
}
