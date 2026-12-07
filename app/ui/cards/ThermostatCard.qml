import QtQuick 2.5
import "../Util.js" as U
import "../components"

CardFrame {
    id: th
    property var card
    readonly property string entity: card ? card.entity : ""
    readonly property var s: app.states[entity]
    readonly property var a: s && s.a ? s.a : ({})
    readonly property real step: a.target_temp_step || 0.5
    title: U.name(entity, card ? card.name : "", s)

    function setTo(t) {
        var lo = a.min_temp !== undefined ? a.min_temp : 5, hi = a.max_temp !== undefined ? a.max_temp : 35
        t = Math.max(lo, Math.min(hi, Math.round(t / step) * step))
        app.call(U.domain(entity), U.domain(entity) === "humidifier" ? "set_humidity" : "set_temperature",
                 U.domain(entity) === "humidifier" ? { humidity: t } : { temperature: t }, { entity_id: entity })
    }

    Text {
        text: "Now " + (th.a.current_temperature !== undefined ? U.roundNum(String(th.a.current_temperature)) + " °C" : "—")
              + (th.a.hvac_action ? "  ·  " + th.a.hvac_action : "")
        font.pixelSize: app.fontS; color: app.grey
    }
    Row {
        spacing: app.gap
        Btn { text: "−"; width: app.target; fontSize: app.fontL; enabled: th.a.temperature !== undefined; onClicked: th.setTo(th.a.temperature - th.step) }
        Text {
            width: 220; height: app.target; horizontalAlignment: Text.AlignHCenter; verticalAlignment: Text.AlignVCenter
            text: th.a.temperature !== undefined ? U.roundNum(String(th.a.temperature)) + " °C" : (th.s ? th.s.s : "—")
            font.pixelSize: app.fontL; font.bold: true
        }
        Btn { text: "+"; width: app.target; fontSize: app.fontL; enabled: th.a.temperature !== undefined; onClicked: th.setTo(th.a.temperature + th.step) }
    }
}
