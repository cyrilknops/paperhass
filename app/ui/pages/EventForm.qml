import QtQuick 2.5
import "../Util.js" as U
import "../components"

// Add an event. Dates and times use +/- buttons; only title and notes need the keyboard.
Item {
    id: ef
    property string calendar: ""
    property var day: U.startOfDay(new Date())
    property bool allDay: false
    property int startMin: 9 * 60
    property int duration: 60
    property bool saving: false

    readonly property var writable: (app.settings.available || []).filter(function (c) {
        return (app.settings.writable || []).indexOf(c.id) >= 0
    })

    function reset() {
        title.text = ""; notes.text = ""; allDay = false; saving = false
        day = U.startOfDay(eventFormDate || new Date())
        var now = new Date(); startMin = Math.min(22 * 60, (now.getHours() + 1) * 60); duration = 60
        if (writable.length > 0 && !writable.some(function (c) { return c.id === calendar })) calendar = writable[0].id
    }
    onVisibleChanged: if (visible) reset()

    function save() {
        var s, e
        if (allDay) { s = U.ymd(day); e = U.ymd(U.addDays(day, 1)) }
        else {
            var sd = new Date(day.getFullYear(), day.getMonth(), day.getDate(), 0, startMin)
            s = sd.toISOString(); e = new Date(sd.getTime() + duration * 60000).toISOString()
        }
        saving = true
        app.send(U.F_CAL_CREATE, { calendar: calendar, summary: title.text, start: s, end: e, all_day: allDay, description: notes.text })
    }
    Connections {
        target: app
        function onCalResultChanged() {
            if (!ef.visible || !ef.saving) return
            ef.saving = false
            if (app.calResult.ok) app.page = "calendar"
            else app.showError("Not saved: " + app.calResult.error)
        }
    }

    Pager {
        id: pager
        anchors { fill: parent; margins: app.pad }
        contentHeight: form.height + app.pad
        Column {
            id: form
            width: pager.width - app.target - app.gap
            spacing: app.gap
            Text { text: "New event"; font.pixelSize: app.fontL; font.bold: true }

            Text { text: "Calendar"; font.pixelSize: app.fontS; color: app.grey }
            Flow {
                width: parent.width; spacing: app.gap / 2
                Repeater {
                    model: ef.writable
                    Btn { text: modelData.name; checked: ef.calendar === modelData.id; onClicked: ef.calendar = modelData.id }
                }
            }
            Text { text: "Title"; font.pixelSize: app.fontS; color: app.grey }
            Field { id: title; placeholder: "What?" }

            Text { text: "Date"; font.pixelSize: app.fontS; color: app.grey }
            Row {
                spacing: app.gap
                Btn { text: "◀"; width: app.target; onClicked: ef.day = U.addDays(ef.day, -1) }
                Text { width: 460; height: app.target; verticalAlignment: Text.AlignVCenter; horizontalAlignment: Text.AlignHCenter
                       text: U.dayLabel(ef.day); font.pixelSize: app.fontM; font.bold: true }
                Btn { text: "▶"; width: app.target; onClicked: ef.day = U.addDays(ef.day, 1) }
                Btn { text: "All day"; checked: ef.allDay; onClicked: ef.allDay = !ef.allDay }
            }

            Column {
                visible: !ef.allDay
                spacing: app.gap
                Text { text: "Start"; font.pixelSize: app.fontS; color: app.grey }
                Row {
                    spacing: app.gap
                    Btn { text: "−1h"; onClicked: ef.startMin = Math.max(0, ef.startMin - 60) }
                    Btn { text: "−15"; onClicked: ef.startMin = Math.max(0, ef.startMin - 15) }
                    Text { width: 200; height: app.target; verticalAlignment: Text.AlignVCenter; horizontalAlignment: Text.AlignHCenter
                           text: U.pad(Math.floor(ef.startMin / 60)) + ":" + U.pad(ef.startMin % 60); font.pixelSize: app.fontL; font.bold: true }
                    Btn { text: "+15"; onClicked: ef.startMin = Math.min(23 * 60 + 45, ef.startMin + 15) }
                    Btn { text: "+1h"; onClicked: ef.startMin = Math.min(23 * 60 + 45, ef.startMin + 60) }
                }
                Text { text: "Duration"; font.pixelSize: app.fontS; color: app.grey }
                Flow {
                    width: form.width; spacing: app.gap / 2
                    Repeater {
                        model: [15, 30, 60, 90, 120, 180, 240]
                        Btn { text: modelData < 60 ? modelData + " min" : (modelData / 60) + " h"; checked: ef.duration === modelData; onClicked: ef.duration = modelData }
                    }
                }
            }

            Text { text: "Notes"; font.pixelSize: app.fontS; color: app.grey }
            Field { id: notes; multiline: true; placeholder: "Optional" }

            Row {
                spacing: app.gap
                Btn { text: ef.saving ? "Saving…" : "Save"; checked: true; enabled: !ef.saving && title.text.trim() !== "" && ef.calendar !== ""; onClicked: ef.save() }
                Btn { text: "Cancel"; onClicked: app.page = "calendar" }
            }
        }
    }
}
