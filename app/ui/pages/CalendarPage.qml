import QtQuick
import "../Util.js" as U
import "../components"

Item {
    id: cp
    property bool week: false
    property var anchorDate: U.startOfDay(new Date())
    readonly property var start: week ? U.startOfWeek(anchorDate) : U.startOfDay(anchorDate)
    readonly property int days: week ? 7 : 1
    readonly property var groups: U.groupByDay(app.calEvents.events || [], start, days)
    readonly property bool loading: app.calEvents.start !== start.toISOString()

    function load() {
        app.send(U.F_CAL_RANGE, { start: start.toISOString(), end: U.addDays(start, days).toISOString() })
    }
    function calName(id) {
        var a = app.settings.available || []
        for (var i = 0; i < a.length; i++) if (a[i].id === id) return a[i].name
        return id.replace("calendar.", "")
    }

    onVisibleChanged: if (visible) load()
    onStartChanged: if (visible) load()
    onDaysChanged: if (visible) load()
    Connections {
        target: app
        function onStatusChanged() { if (cp.visible && app.status.state === "connected" && cp.loading) cp.load() }
        function onCalResultChanged() { if (app.calResult && app.calResult.ok) cp.load() }
    }
    Timer { interval: 15 * 60 * 1000; repeat: true; running: cp.visible; onTriggered: cp.load() }

    Column {
        id: head
        anchors { top: parent.top; left: parent.left; right: parent.right; margins: app.pad }
        spacing: app.gap
        Flow {
            width: parent.width; spacing: app.gap / 2
            Btn { text: "Day"; checked: !cp.week; onClicked: cp.week = false }
            Btn { text: "Week"; checked: cp.week; onClicked: cp.week = true }
            Btn { icon: "mdi:chevron-left"; width: app.target; onClicked: cp.anchorDate = U.addDays(cp.anchorDate, -cp.days) }
            Btn { text: "Today"; onClicked: cp.anchorDate = U.startOfDay(new Date()) }
            Btn { icon: "mdi:chevron-right"; width: app.target; onClicked: cp.anchorDate = U.addDays(cp.anchorDate, cp.days) }
            Btn {
                icon: "mdi:plus"; text: "Event"
                // enabled when HA has a calendar that takes new events; the tablet adds only to the ones chosen
                // in Settings ("Add"), so without a choice the tap opens Settings with a hint
                enabled: (app.settings.available || []).some(function (c) { return c.can_create })
                onClicked: {
                    if ((app.settings.writable || []).length === 0) {
                        app.showError("Choose a calendar for new events: tap Add next to it, then Save.")
                        app.page = "settings"; app.send(U.F_GET_SETTINGS)
                    } else { eventFormDate = cp.anchorDate; app.page = "event" }
                }
            }
        }
        Text {
            text: cp.week ? "Week of " + U.dayLabel(cp.start) : U.dayLabel(cp.start)
            font.pixelSize: app.fontL; font.bold: true
        }
    }

    Pager {
        id: pager
        anchors { top: head.bottom; left: parent.left; right: parent.right; bottom: parent.bottom; margins: app.pad }
        contentHeight: list.height + app.pad
        Column {
            id: list
            width: pager.width - app.target - app.gap
            spacing: app.gap
            Text { visible: cp.loading; text: "Loading…"; font.pixelSize: app.fontS; color: app.grey }
            Repeater {
                model: cp.loading ? [] : cp.groups
                Column {
                    width: list.width
                    spacing: 6
                    Text { visible: cp.week; text: modelData.label; font.pixelSize: app.fontM; font.bold: true }
                    Rectangle { visible: cp.week; width: parent.width; height: 2; color: app.ink }
                    Text { visible: modelData.events.length === 0; text: "No events"; font.pixelSize: app.fontS; color: app.grey }
                    Repeater {
                        model: modelData.events
                        Row {
                            width: list.width
                            spacing: app.gap
                            Text { width: 230; text: modelData.time; font.pixelSize: app.fontS; font.bold: true }
                            Column {
                                width: parent.width - 230 - app.gap
                                Text { width: parent.width; wrapMode: Text.Wrap; text: modelData.summary; font.pixelSize: app.fontS }
                                Text {
                                    width: parent.width; elide: Text.ElideRight; color: app.grey; font.pixelSize: app.fontS - 4
                                    text: cp.calName(modelData.calendar) + (modelData.location ? " · " + modelData.location : "")
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
