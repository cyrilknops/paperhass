import QtQuick 2.5
import "../Util.js" as U
import "../components"

// Lovelace calendar card: shows the next event per calendar (from entity state) and opens the agenda.
CardFrame {
    property var card
    title: card && card.title ? card.title : "Calendar"
    Repeater {
        model: card ? card.entities : []
        Text {
            readonly property var s: app.states[modelData]
            width: parent.width; wrapMode: Text.Wrap
            font.pixelSize: app.fontS
            text: U.name(modelData, "", s) + ": " + (s && s.a && s.a.message
                  ? s.a.message + (s.a.start_time ? " (" + s.a.start_time.substr(5, 11).replace("T", " ") + ")" : "")
                  : "no upcoming event")
        }
    }
    Btn { text: "Open agenda"; onClicked: app.page = "calendar" }
}
