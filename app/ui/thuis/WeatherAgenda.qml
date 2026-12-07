import QtQuick 2.5

// Weather now + 5 days, then the agenda (Thuis right column).
Card {
    id: wa
    readonly property var h: home.header || ({})
    clip: true
    Column {
        id: col
        x: 30; y: 26; width: parent.width - 60
        spacing: 16
        Row {
            spacing: 22
            Icon { name: wa.h.weather_icon || "mdi:weather-cloudy"; size: 96; anchors.verticalCenter: parent.verticalCenter }
            Column {
                anchors.verticalCenter: parent.verticalCenter
                Text { text: wa.h.outside || wa.h.weather_temp || "–"; font.pixelSize: app.fontXL; font.bold: true }
                Text { text: (wa.h.weather || "") + (wa.h.humidity ? ", " + wa.h.humidity : ""); font.pixelSize: app.fontXS; color: app.grey }
            }
        }
        Row {
            spacing: 10
            Repeater {
                model: app.forecast
                Rectangle {
                    width: (col.width - 40) / 5; height: 150; radius: 16
                    color: index === 0 ? app.light : "white"
                    border.width: index === 0 ? 0 : 1; border.color: app.light
                    Column {
                        anchors.centerIn: parent; spacing: 4
                        Text { anchors.horizontalCenter: parent.horizontalCenter; text: modelData.day; font.pixelSize: 22; color: app.grey }
                        Icon { anchors.horizontalCenter: parent.horizontalCenter; name: modelData.icon; size: 46 }
                        Text { anchors.horizontalCenter: parent.horizontalCenter; text: modelData.max + " " + modelData.min; font.pixelSize: app.fontXS; font.bold: true }
                    }
                }
            }
        }
        Rectangle { width: parent.width; height: 2; color: app.light }
        Repeater {
            model: app.agenda
            Column {
                width: col.width; spacing: 6
                Text { text: modelData.label; font.pixelSize: app.fontXS; color: app.grey; topPadding: 4 }
                Repeater {
                    model: modelData.events
                    Row {
                        spacing: 14
                        Text { width: 190; text: modelData.time; font.pixelSize: app.fontXS; color: app.ink }
                        // calendar marker: solid bar for the first calendar style, hollow for others
                        Rectangle { width: 7; height: 30; color: modelData.style === "eik" ? "white" : app.ink; border.width: 2; border.color: app.ink; anchors.verticalCenter: parent.verticalCenter }
                        Text { width: col.width - 230; elide: Text.ElideRight; text: modelData.summary; font.pixelSize: app.fontXS; font.bold: true }
                    }
                }
            }
        }
        Text { visible: app.agenda.length === 0; text: "Geen afspraken"; font.pixelSize: app.fontXS; color: app.grey }
    }
    MouseArea { z: -1; anchors.fill: parent; onClicked: app.page = "calendar" }
}
