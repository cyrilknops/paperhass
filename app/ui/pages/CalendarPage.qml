import QtQuick
import "../Util.js" as U
import "../components"

Item {
    id: cp
    readonly property string mode: app.calendarMode   // day, week or month; kept on app, so it stays between visits
    readonly property bool week: mode === "week"
    readonly property bool month: mode === "month"
    readonly property int weekStart: app.settings.week_start === undefined ? 1 : app.settings.week_start
    property var anchorDate: U.startOfDay(new Date())
    readonly property var start: month ? U.startOfWeek(U.startOfMonth(anchorDate), weekStart)
                               : week ? U.startOfWeek(anchorDate, weekStart) : U.startOfDay(anchorDate)
    readonly property int days: month ? U.monthGridDays(anchorDate, weekStart) : week ? 7 : 1
    function step(n) { anchorDate = month ? U.addMonths(anchorDate, n) : U.addDays(anchorDate, n * days) }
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
            Btn { text: "Day"; checked: cp.mode === "day"; onClicked: app.calendarMode = "day" }
            Btn { text: "Week"; checked: cp.week; onClicked: app.calendarMode = "week" }
            Btn { text: "Month"; checked: cp.month; onClicked: app.calendarMode = "month" }
            Btn { icon: "mdi:chevron-left"; width: app.target; onClicked: cp.step(-1) }
            Btn { text: "Today"; onClicked: cp.anchorDate = U.startOfDay(new Date()) }
            Btn { icon: "mdi:chevron-right"; width: app.target; onClicked: cp.step(1) }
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
            text: cp.month ? U.monthLabel(cp.anchorDate) : cp.week ? "Week of " + U.dayLabel(cp.start) : U.dayLabel(cp.start)
            font.pixelSize: app.fontL; font.bold: true
        }
    }

    // Month: weekday row, then whole weeks; a day shows up to 3 events (all-day first) and "+N more".
    // Tap a day for its Day view.
    Item {
        id: grid
        visible: cp.month
        anchors { top: head.bottom; left: parent.left; right: parent.right; bottom: parent.bottom; margins: app.pad }
        readonly property int rows: Math.max(1, cp.days / 7)
        readonly property real cw: width / 7
        readonly property int hh: 48
        readonly property real rh: (height - hh) / rows
        readonly property string today: U.ymd(new Date())
        Repeater {
            model: 7
            Text {
                x: index * grid.cw; width: grid.cw; height: grid.hh
                horizontalAlignment: Text.AlignHCenter; verticalAlignment: Text.AlignVCenter
                text: U.weekdayShort((cp.weekStart + index) % 7); font.pixelSize: app.fontXS; font.bold: true; color: app.grey
            }
        }
        Text { visible: cp.loading; y: grid.hh; text: "Loading…"; font.pixelSize: app.fontS; color: app.grey }
        Repeater {
            model: cp.loading || !cp.month ? [] : cp.groups
            Rectangle {
                id: cell
                readonly property bool inMonth: modelData.date.getMonth() === cp.anchorDate.getMonth()
                readonly property bool isToday: U.ymd(modelData.date) === grid.today
                readonly property int lineH: app.fontXS
                readonly property int room: Math.max(0, Math.floor((height - 52) / (lineH + 4)))
                readonly property int total: modelData.events.length
                readonly property int shown: total <= Math.min(3, room) ? total : Math.max(0, Math.min(3, room) - 1)
                x: (index % 7) * grid.cw; y: grid.hh + Math.floor(index / 7) * grid.rh
                width: grid.cw + 1; height: grid.rh + 1
                color: "white"; border.width: 1; border.color: app.light
                Rectangle {
                    x: 8; y: 6; width: 44; height: 40; radius: 20
                    color: cell.isToday ? app.ink : "transparent"
                    Text {
                        anchors.centerIn: parent; text: modelData.date.getDate()
                        font.pixelSize: app.fontXS; font.bold: true
                        color: cell.isToday ? "white" : (cell.inMonth ? app.ink : app.light)
                    }
                }
                Column {
                    x: 8; y: 50; width: cell.width - 16; spacing: 4
                    Repeater {
                        model: modelData.events.slice(0, cell.shown)
                        Text {
                            width: parent.width; elide: Text.ElideRight
                            text: (modelData.all_day ? "" : modelData.time.split(" – ")[0] + " ") + modelData.summary
                            font.pixelSize: cell.lineH - 4; font.bold: modelData.all_day
                            color: cell.inMonth ? app.ink : app.grey
                        }
                    }
                    Text {
                        visible: cell.total > cell.shown
                        text: "+" + (cell.total - cell.shown) + " more"
                        font.pixelSize: cell.lineH - 4; color: app.grey
                    }
                }
                MouseArea { anchors.fill: parent; onClicked: { cp.anchorDate = modelData.date; app.calendarMode = "day" } }
            }
        }
    }

    Pager {
        id: pager
        visible: !cp.month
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
