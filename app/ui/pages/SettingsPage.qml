import QtQuick
import "../Util.js" as U
import "../components"

Item {
    id: sp
    property var show: []
    property var write: []
    property int weekStart: 1   // 1 = Monday, 0 = Sunday (month view)
    property int turn: 90
    property string house: ""   // "" = auto (custom panel first), "panel" or "dashboard"
    readonly property bool twoHouses: (app.settings.house_configs || []).length > 1

    function copy() {
        dash.text = app.settings.dashboard || ""
        show = (app.settings.calendars || []).slice()
        write = (app.settings.writable || []).slice()
        turn = app.settings.rotation === undefined ? 90 : app.settings.rotation
        weekStart = app.settings.week_start === undefined ? 1 : app.settings.week_start
        house = app.settings.house_config || app.settings.house_config_used || ""
    }
    function flip(list, id) {
        var l = list.slice(), i = l.indexOf(id)
        if (i >= 0) l.splice(i, 1); else l.push(id)
        return l
    }
    onVisibleChanged: if (visible) copy()
    Connections { target: app; function onSettingsChanged() { if (sp.visible) sp.copy() } }

    Pager {
        id: pager
        anchors { fill: parent; margins: app.pad }
        contentHeight: col.height + app.pad
        Column {
            id: col
            width: pager.width - app.target - app.gap
            spacing: app.gap
            Text { text: "Settings"; font.pixelSize: app.fontL; font.bold: true }

            // Only when HA has both: a custom panel (panel_path) and the PaperHass Dashboard integration
            Text { visible: sp.twoHouses; text: "House config"; font.pixelSize: app.fontM; font.bold: true }
            Text {
                visible: sp.twoHouses
                width: parent.width; wrapMode: Text.Wrap; font.pixelSize: app.fontS - 4; color: app.grey
                text: "Home Assistant has two: your custom panel (panel_path) and the PaperHass Dashboard integration. Pick the one for the Dashboard design."
            }
            Row {
                visible: sp.twoHouses
                spacing: app.gap
                Btn { text: "Custom panel"; checked: sp.house !== "dashboard"; onClicked: sp.house = "panel" }
                Btn { text: "PaperHass Dashboard"; checked: sp.house === "dashboard"; onClicked: sp.house = "dashboard" }
            }

            Text { text: "Dashboard (url_path, for example dashboard-tablet)"; font.pixelSize: app.fontS; color: app.grey }
            Text {
                width: parent.width; wrapMode: Text.Wrap; font.pixelSize: app.fontS - 4; color: app.grey
                text: app.design ? "Not used now: the Dashboard design loads its house config by itself. This dashboard is only for the classic view."
                                : "The HA dashboard for the classic view. Empty = the default dashboard."
            }
            Field { id: dash; placeholder: "Default dashboard" }

            Text { text: "Calendars"; font.pixelSize: app.fontM; font.bold: true }
            Text {
                width: parent.width; wrapMode: Text.Wrap; font.pixelSize: app.fontS - 4; color: app.grey
                text: "Show: the calendar is in the agenda (none selected = all). Add: you can add events to it."
            }
            Repeater {
                model: app.settings.available || []
                Row {
                    spacing: app.gap
                    Text { width: col.width - 2 * 180 - 2 * app.gap; height: app.target; verticalAlignment: Text.AlignVCenter
                           elide: Text.ElideRight; text: modelData.name; font.pixelSize: app.fontS }
                    Btn { width: 180; text: "Show"; checked: sp.show.indexOf(modelData.id) >= 0; onClicked: sp.show = sp.flip(sp.show, modelData.id) }
                    Btn { width: 180; text: "Add"; enabled: modelData.can_create; checked: sp.write.indexOf(modelData.id) >= 0
                          onClicked: sp.write = sp.flip(sp.write, modelData.id) }
                }
            }
            Text { visible: (app.settings.available || []).length === 0; text: "No calendar entities found."; font.pixelSize: app.fontS; color: app.grey }

            Text { text: "Screen"; font.pixelSize: app.fontM; font.bold: true }
            Row {
                spacing: app.gap
                // 90 and 270 are both landscape: the screen turned a quarter right or left
                Btn { icon: "mdi:crop-portrait"; text: "Portrait"; checked: sp.turn === 0; onClicked: sp.turn = 0 }
                Btn { icon: "mdi:rotate-right"; text: "Landscape, turned right"; checked: sp.turn === 90; onClicked: sp.turn = 90 }
                Btn { icon: "mdi:rotate-left"; text: "Landscape, turned left"; checked: sp.turn === 270; onClicked: sp.turn = 270 }
            }

            Text { text: "Week starts on"; font.pixelSize: app.fontM; font.bold: true }
            Row {
                spacing: app.gap
                Btn { text: "Monday"; checked: sp.weekStart === 1; onClicked: sp.weekStart = 1 }
                Btn { text: "Sunday"; checked: sp.weekStart === 0; onClicked: sp.weekStart = 0 }
            }

            Text { text: "Keyboard"; font.pixelSize: app.fontM; font.bold: true }
            Row {
                spacing: app.gap
                Btn { text: "PaperHass"; checked: app.useOwnKeyboard; onClicked: app.useOwnKeyboard = true }
                Btn { text: "reMarkable"; checked: !app.useOwnKeyboard; onClicked: app.useOwnKeyboard = false }
            }
            Text {
                visible: !app.useOwnKeyboard
                width: parent.width; wrapMode: Text.Wrap; font.pixelSize: app.fontS - 4; color: app.grey
                text: "The reMarkable keyboard is only used in portrait. It is always drawn in portrait, so in landscape PaperHass uses its own keyboard."
            }

            Row {
                spacing: app.gap
                Btn { text: "Save"; checked: true; onClicked: app.send(U.F_SAVE_SETTINGS, { dashboard: dash.text.trim(), calendars: sp.show, writable: sp.write, rotation: sp.turn, week_start: sp.weekStart, house_config: sp.house }) }
                Btn { text: "Reload"; onClicked: app.send(U.F_REFRESH) }
            }
            Text {
                width: parent.width; wrapMode: Text.Wrap; font.pixelSize: app.fontS - 4; color: app.grey
                text: "Config file: " + (app.settings.config_path || "") + "\nHome Assistant " + (app.status.ha_version || "—")
                      + "\nPaperHass " + (app.settings.version || "—")
                      + "\nURL and token: edit the config file or run scripts/install.sh again."
            }
        }
    }
}
