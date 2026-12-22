import QtQuick

// "Goedemiddag, <name>" · date and weather · people · clock · actions
Item {
    id: hd
    readonly property var h: home.header || ({})
    // HA local time: the tablet clock runs in UTC, so shift by the HA offset
    readonly property var now: new Date(clock.now + (h.tz_offset || 0) * 60000)
    readonly property int hour: now.getUTCHours()
    readonly property var days: app.trDays()
    readonly property var months: app.trMonths()
    function pad(n) { return n < 10 ? "0" + n : "" + n }
    height: 150

    Column {
        anchors { left: parent.left; verticalCenter: parent.verticalCenter }
        spacing: 6
        Text {
            text: app.tr(hd.hour < 6 ? "greet_night" : hd.hour < 12 ? "greet_morning" : hd.hour < 18 ? "greet_afternoon" : "greet_evening") + (hd.h.name ? ", " + hd.h.name : "")
            font.pixelSize: app.fontXL; font.bold: true; color: app.ink
        }
        Text {
            text: hd.days[hd.now.getUTCDay()].charAt(0).toUpperCase() + hd.days[hd.now.getUTCDay()].slice(1) + " " + hd.now.getUTCDate() + " " + hd.months[hd.now.getUTCMonth()]
                  + (hd.h.outside ? ", " + hd.h.outside + app.tr("outside") : "") + (hd.h.weather ? app.tr("and") + hd.h.weather.toLowerCase() : "")
            font.pixelSize: app.fontS; color: app.grey
        }
    }

    Row {
        anchors { right: parent.right; verticalCenter: parent.verticalCenter }
        spacing: 18
        Repeater {
            model: hd.h.persons || []
            Rectangle {
                anchors.verticalCenter: parent.verticalCenter
                height: 84; radius: 42; width: prow.implicitWidth + 44
                color: "white"; border.width: 2; border.color: modelData.home ? app.ink : app.light
                Row {
                    id: prow
                    anchors.centerIn: parent
                    spacing: 12
                    Rectangle {
                        width: 52; height: 52; radius: 26; color: modelData.home ? app.ink : app.light
                        anchors.verticalCenter: parent.verticalCenter
                        Text { anchors.centerIn: parent; text: modelData.name.charAt(0); color: "white"; font.pixelSize: 28; font.bold: true }
                    }
                    Column {
                        anchors.verticalCenter: parent.verticalCenter
                        Text { text: modelData.name; font.pixelSize: app.fontXS; font.bold: true; color: app.ink }
                        Text { text: modelData.place; font.pixelSize: app.fontXS; color: app.grey }
                    }
                }
            }
        }
        Text {
            anchors.verticalCenter: parent.verticalCenter
            text: hd.pad(hd.hour) + ":" + hd.pad(hd.now.getUTCMinutes())
            font.pixelSize: app.fontXL; font.bold: true; color: app.ink
            leftPadding: 10; rightPadding: 6
        }
        IconButton { anchors.verticalCenter: parent.verticalCenter; icon: "mdi:refresh"; onClicked: app.send(2) }
        IconButton { anchors.verticalCenter: parent.verticalCenter; icon: "mdi:cog-outline"; checked: app.page === "settings"; onClicked: app.page = app.page === "settings" ? "thuis" : "settings" }
        IconButton { anchors.verticalCenter: parent.verticalCenter; icon: "mdi:close"; onClicked: app.close() }
    }
}
