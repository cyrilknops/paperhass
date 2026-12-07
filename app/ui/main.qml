import QtQuick 2.5
import net.asivery.AppLoad 1.0
import "Util.js" as U
import "components"
import "pages"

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
    readonly property color light: "#e6e6e6"
    readonly property int gap: 20
    readonly property int pad: 24
    readonly property int target: 120          // ≈10 mm at 226 dpi
    readonly property int fontS: 26
    readonly property int fontM: 32
    readonly property int fontL: 44

    // ---- shared state ----
    property var layout: null
    property var states: ({})
    property var settings: ({ dashboard: "", calendars: [], writable: [], available: [] })
    property var status: ({ state: "connecting", message: "", last_update: 0 })
    property string errorText: ""
    property string page: "dashboard"
    property var calEvents: ({ start: "", end: "", events: [] })
    property var calResult: null
    property bool useOwnKeyboard: true
    property var kbTarget: null                // TextEdit that receives keys
    property var eventFormDate: null           // day preselected in the event form

    function send(type, obj) { endpoint.sendMessage(type, obj === undefined ? "" : JSON.stringify(obj)) }
    function toggle(id) { send(U.F_TOGGLE, { entity_id: id }) }
    function call(domain, service, data, target) { send(U.F_CALL, { domain: domain, service: service, data: data || null, target: target || null }) }
    function st(id) { return states[id] }
    function showError(t) { errorText = t; errorTimer.restart() }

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
            case U.B_ERROR: app.showError(v.message); break
            }
        }
    }
    Component.onCompleted: send(U.F_HELLO)

    Timer { id: errorTimer; interval: 8000; onTriggered: app.errorText = "" }
    Timer { id: clock; interval: 30000; repeat: true; running: true; property real now: Date.now(); onTriggered: now = Date.now() }

    // ---- top bar ----
    Rectangle {
        id: bar
        anchors { top: parent.top; left: parent.left; right: parent.right }
        height: app.target + 20
        color: "white"
        Row {
            anchors { left: parent.left; leftMargin: app.pad; verticalCenter: parent.verticalCenter }
            spacing: app.gap / 2
            Btn { text: "Home"; checked: app.page === "dashboard"; onClicked: app.page = "dashboard" }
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

    // ---- status line ----
    Rectangle {
        id: statusLine
        anchors { top: bar.bottom; left: parent.left; right: parent.right }
        height: 56
        color: app.status.state === "connected" ? "white" : app.light
        Text {
            anchors { left: parent.left; leftMargin: app.pad; right: parent.right; rightMargin: app.pad; verticalCenter: parent.verticalCenter }
            elide: Text.ElideRight
            font.pixelSize: app.fontS
            color: app.ink
            text: {
                var s = app.status
                var head = s.state === "connected" ? "● Connected" : s.state === "no_config" ? "○ No configuration"
                         : s.state === "error" ? "○ Error" : s.state === "disconnected" ? "○ Disconnected" : "◌ Connecting"
                var tail = s.state === "connected" ? "updated " + U.timeAgo(s.last_update, clock.now) : (s.message || "")
                return head + "  ·  " + tail
            }
        }
        Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: 1; color: app.grey }
    }

    // ---- pages ----
    Item {
        id: content
        anchors { top: statusLine.bottom; left: parent.left; right: parent.right; bottom: keyboard.visible ? keyboard.top : parent.bottom }
        DashboardPage { anchors.fill: parent; visible: app.page === "dashboard" }
        CalendarPage { objectName: "calendarPage"; anchors.fill: parent; visible: app.page === "calendar" }
        EventForm { anchors.fill: parent; visible: app.page === "event" }
        SettingsPage { anchors.fill: parent; visible: app.page === "settings" }
        SetupHelp { anchors.fill: parent; visible: app.status.state === "no_config" }
    }

    // ---- error toast ----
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
        visible: app.useOwnKeyboard && app.kbTarget !== null
    }
}
