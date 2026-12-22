import QtQuick
import net.asivery.AppLoad 1.0
import "Util.js" as U
import "design/Tr.js" as Tr
import "components"
import "pages"
import "design"

// PaperHass root. AppLoad needs `signal close` and `function unloading()`.
Rectangle {
    id: app
    anchors.fill: parent
    color: "white"

    signal close
    function unloading() { endpoint.terminate() }

    // ---- e-ink theme: black, white, two greys, no animation ----
    readonly property color ink: "black"
    readonly property color grey: "#5a5a5a"
    readonly property color light: "#e2e2e2"
    readonly property int gap: 20
    readonly property int pad: 24
    readonly property int target: 120          // ≈10 mm at 226 dpi
    readonly property int fontXS: 26
    readonly property int fontS: 30
    readonly property int fontM: 38
    readonly property int fontL: 48
    readonly property int fontXL: 64
    readonly property string iconFont: mdiFont.name

    FontLoader { id: mdiFont; source: "../fonts/mdi.ttf" }

    // ---- shared state ----
    property var layout: null
    property var states: ({})
    property var settings: ({ dashboard: "", calendars: [], writable: [], available: [], rotation: 90 })
    property var status: ({ state: "connecting", message: "", last_update: 0 })
    property string errorText: ""
    property string toastText: ""
    property string page: "home"
    property string roomId: ""
    property var calEvents: ({ start: "", end: "", events: [] })
    property string calendarMode: "day"        // Agenda: day, week or month
    property var calResult: null
    property var forecast: []
    property var agenda: []
    property bool useOwnKeyboard: true
    // The reMarkable keyboard is always drawn in portrait and does not know about our turned UI,
    // so in landscape PaperHass always uses its own keyboard.
    readonly property bool ownKeyboard: useOwnKeyboard || turned
    function closeKeyboard() {
        if (kbTarget) kbTarget.focus = false
        kbTarget = null
        Qt.inputMethod.hide()
    }
    property var kbTarget: null                // TextEdit that receives keys
    property var eventFormDate: null           // day preselected in the event form

    // home model: one property per section, so a change redraws only that part
    QtObject {
        id: home
        property string mode: ""
        property string lang: "nl"
        property var header: null
        property var facts: null
        property var room: null
        property var snel: null
        property var robot: null
        property var energy: null
        property var floors: null
        property var klimaat: null
        property var veiligheid: null
    }
    readonly property bool design: home.mode === "design"

    function send(type, obj) { endpoint.sendMessage(type, obj === undefined ? "" : JSON.stringify(obj)) }
    // Optimistic toggles: a button shows its new state at once. It goes back when the backend reports an
    // error for that entity, and after PENDING_MS it follows Home Assistant again (by then HA has the new state).
    readonly property int pendingMs: 10000
    property var pending: ({})                 // entity_id -> { want: bool, at: ms }
    function on(id, serverOn) { var p = pending[id]; return p ? p.want : !!serverOn }
    function toggle(id, serverOn) {
        var cur = on(id, serverOn === undefined ? U.isOn(states[id]) : serverOn)
        var p = Object.assign({}, pending); p[id] = { want: !cur, at: Date.now() }; pending = p
        send(U.F_TOGGLE, { entity_id: id })
    }
    function settle(id) { if (id in pending) { var p = Object.assign({}, pending); delete p[id]; pending = p } }
    Timer {
        interval: 1000; repeat: true; running: Object.keys(app.pending).length > 0
        onTriggered: {
            var now = Date.now(), p = {}, changed = false
            for (var k in app.pending) { if (now - app.pending[k].at < app.pendingMs) p[k] = app.pending[k]; else changed = true }
            if (changed) app.pending = p
        }
    }
    function call(domain, service, data, target) { send(U.F_CALL, { domain: domain, service: service, data: data || null, target: target || null }) }
    function st(id) { return states[id] }
    function showError(t) { errorText = t; errorTimer.restart() }
    function toast(t) { toastText = t; toastTimer.restart() }
    function runScript(id, name) { call("script", "turn_on", null, { entity_id: id }); toast(name) }
    function stepClimate(c, dir) {
        if (!c || c.target === null || c.target === undefined) return
        var t = Math.max(c.min, Math.min(c.max, Math.round((c.target + dir * c.step) / c.step) * c.step))
        call("climate", "set_temperature", { temperature: t }, { entity_id: c.entity })
    }
    function openRoom(id) { roomId = id; page = "room" }
    function findArea(id) {
        var f = home.floors || []
        for (var i = 0; i < f.length; i++) for (var j = 0; j < f[i].areas.length; j++) if (f[i].areas[j].area_id === id) return f[i].areas[j]
        return null
    }
    function findDevice(entity) {
        var f = home.floors || []
        for (var i = 0; i < f.length; i++) for (var j = 0; j < f[i].areas.length; j++) {
            var d = f[i].areas[j].devices
            for (var k = 0; k < d.length; k++) if (d[k].entity === entity) return d[k]
        }
        return null
    }
    function tr(key) { return Tr.t(home.lang, key) }
    function trDays() { return Tr.days(home.lang) }
    function trMonths() { return Tr.months(home.lang) }
    function ago(ms) { return U.timeAgo(ms, clock.now).replace("just now", tr("just_now")).replace(" min ago", tr("min_ago")).replace("never", tr("never")) }

    AppLoad {
        id: endpoint
        applicationID: "paperhass"
        onMessageReceived: (type, contents) => {
            var v = null
            try { v = contents ? JSON.parse(contents) : null } catch (e) { console.log("bad json", type); return }
            switch (type) {
            case U.B_STATUS: app.status = v; break
            case U.B_LAYOUT: app.layout = v; break
            case U.B_STATES: app.states = v; break
            case U.B_SETTINGS: app.settings = v; break
            case U.B_CAL_EVENTS: app.calEvents = v; break
            case U.B_CAL_RESULT: app.calResult = v; break
            case U.B_ERROR: if (v.entity) app.settle(v.entity); app.showError(v.message); break
            case U.B_HOME: if (v.section in home) home[v.section] = v.data; break
            case U.B_FORECAST: app.forecast = v || []; break
            case U.B_AGENDA: app.agenda = v || []; break
            }
        }
    }
    Component.onCompleted: send(U.F_HELLO)

    Timer { id: errorTimer; interval: 8000; onTriggered: app.errorText = "" }
    Timer { id: toastTimer; interval: 3000; onTriggered: app.toastText = "" }
    // the clock moves once a minute: one small screen update
    Timer { id: clock; interval: 60000 - (Date.now() % 60000); repeat: true; running: true; property real now: Date.now()
            onTriggered: { now = Date.now(); interval = 60000 - (now % 60000) } }

    // ---- landscape: the screen is portrait, so the UI turns 90° (setting: 0, 90 or 270) ----
    readonly property int turnBy: settings.rotation === undefined ? 90 : settings.rotation
    readonly property bool turned: turnBy !== 0 && height > width
    Item {
        id: screen
        width: app.turned ? app.height : app.width
        height: app.turned ? app.width : app.height
        anchors.centerIn: parent
        rotation: app.turned ? app.turnBy : 0

        // ================= Dashboard design =================
        DesignShell {
            visible: app.design
            anchors { fill: parent; margins: 44 }
        }

        // ================= classic (Lovelace) design, v0.1 =================
        Item {
            id: classic
            visible: !app.design
            anchors.fill: parent
            Rectangle {
                id: bar
                anchors { top: parent.top; left: parent.left; right: parent.right }
                height: app.target + 20
                Row {
                    anchors { left: parent.left; leftMargin: app.pad; verticalCenter: parent.verticalCenter }
                    spacing: app.gap / 2
                    Btn { text: "Home"; checked: app.page === "home" || app.page === "dashboard"; onClicked: app.page = "home" }
                    Btn { text: "Calendar"; checked: app.page === "calendar" || app.page === "event"; onClicked: app.page = "calendar" }
                    Btn { text: "Settings"; checked: app.page === "settings"; onClicked: { app.page = "settings"; app.send(U.F_GET_SETTINGS) } }
                }
                Row {
                    anchors { right: parent.right; rightMargin: app.pad; verticalCenter: parent.verticalCenter }
                    spacing: app.gap / 2
                    Btn { text: "↻"; width: app.target; onClicked: app.send(U.F_REFRESH) }
                    Btn { text: "✕"; width: app.target; onClicked: app.close() }
                }
                Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: 3; color: app.ink }
            }
            Rectangle {
                id: statusLine
                anchors { top: bar.bottom; left: parent.left; right: parent.right }
                height: 56
                color: app.status.state === "connected" ? "white" : app.light
                Text {
                    anchors { left: parent.left; leftMargin: app.pad; right: parent.right; rightMargin: app.pad; verticalCenter: parent.verticalCenter }
                    elide: Text.ElideRight
                    font.pixelSize: app.fontXS
                    text: {
                        var s = app.status
                        var head = s.state === "connected" ? "● Connected" : s.state === "no_config" ? "○ No configuration"
                                 : s.state === "error" ? "○ Error" : s.state === "disconnected" ? "○ Disconnected" : "◌ Connecting"
                        return head + "  ·  " + (s.state === "connected" ? "updated " + U.timeAgo(s.last_update, clock.now) : (s.message || ""))
                    }
                }
                Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: 1; color: app.grey }
            }
            Item {
                anchors { top: statusLine.bottom; left: parent.left; right: parent.right; bottom: parent.bottom }
                DashboardPage { anchors.fill: parent; visible: app.page === "home" || app.page === "dashboard" }
                CalendarPage { anchors.fill: parent; visible: !app.design && app.page === "calendar" }
                EventForm { anchors.fill: parent; visible: !app.design && app.page === "event" }
                SettingsPage { anchors.fill: parent; visible: !app.design && app.page === "settings" }
                SetupHelp { anchors.fill: parent; visible: app.status.state === "no_config" }
            }
        }

        // ---- toast and error ----
        Rectangle {
            visible: app.toastText !== "" && app.errorText === ""
            anchors { bottom: keyboard.visible ? keyboard.top : parent.bottom; bottomMargin: 40; horizontalCenter: parent.horizontalCenter }
            width: toastT.implicitWidth + 80; height: 90; radius: 45; color: app.ink
            Text { id: toastT; anchors.centerIn: parent; text: app.toastText; color: "white"; font.pixelSize: app.fontS; font.bold: true }
        }
        Rectangle {
            visible: app.errorText !== ""
            anchors { bottom: keyboard.visible ? keyboard.top : parent.bottom; bottomMargin: app.pad; horizontalCenter: parent.horizontalCenter }
            width: parent.width - 2 * app.pad
            height: errText.implicitHeight + 2 * app.pad
            color: app.ink
            Text {
                id: errText
                anchors { fill: parent; margins: app.pad }
                wrapMode: Text.Wrap
                color: "white"
                font.pixelSize: app.fontS
                text: app.errorText
            }
            MouseArea { anchors.fill: parent; onClicked: app.errorText = "" }
        }

        LightPanel { id: lightPanel; anchors.fill: parent }

        Keyboard {
            id: keyboard
            anchors { left: parent.left; right: parent.right; bottom: parent.bottom }
            visible: app.ownKeyboard && app.kbTarget !== null
        }
        // With the reMarkable keyboard: a button at the top to close it (its own close does not
        // always reach the app).
        Btn {
            visible: !app.ownKeyboard && app.kbTarget !== null
            anchors { top: parent.top; topMargin: app.pad; horizontalCenter: parent.horizontalCenter }
            icon: "mdi:keyboard-close"; text: "Close keyboard"; checked: true
            onClicked: app.closeKeyboard()
        }
    }
    // Never two keyboards: if the reMarkable keyboard opens while ours is used, close it.
    Connections {
        target: Qt.inputMethod
        function onVisibleChanged() { if (app.ownKeyboard && Qt.inputMethod.visible) Qt.inputMethod.hide() }
    }
}
