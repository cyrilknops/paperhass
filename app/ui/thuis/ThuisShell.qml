import QtQuick 2.5
import "../pages"

// The Thuis layout: header, tab bar, one page.
Item {
    id: shell
    Header { id: header; anchors { top: parent.top; left: parent.left; right: parent.right } }
    TabBar { id: tabs; anchors { top: header.bottom; topMargin: 10; left: parent.left; right: parent.right } }
    Item {
        id: body
        anchors { top: tabs.bottom; topMargin: 26; left: parent.left; right: parent.right; bottom: parent.bottom }
        ThuisTab { anchors.fill: parent; visible: app.page === "thuis" }
        KamersTab { anchors.fill: parent; visible: app.page === "kamers" }
        RoomSheet { anchors.fill: parent; visible: app.page === "room" }
        KlimaatTab { anchors.fill: parent; visible: app.page === "klimaat" }
        EnergieTab { anchors.fill: parent; visible: app.page === "energie" }
        VeiligheidTab { anchors.fill: parent; visible: app.page === "veiligheid" }
        CalendarPage { objectName: "calendarPage"; anchors.fill: parent; visible: app.page === "calendar" }
        EventForm { anchors.fill: parent; visible: app.page === "event" }
        SettingsPage { anchors.fill: parent; visible: app.page === "settings" }
    }
}
