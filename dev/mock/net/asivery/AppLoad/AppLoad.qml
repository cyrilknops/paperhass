import QtQuick
import "sample.js" as S
import "home-sample.js" as NL
import "home-sample-en.js" as EN
// Desktop stand-in for the AppLoad endpoint. Answers like the backend with sample data.
QtObject {
    property string applicationID: ""
    // --lang=en: the English sample (made from the PaperHass Dashboard config)
    readonly property var sample: Qt.application.arguments.indexOf("--lang=en") >= 0 ? EN : NL
    signal messageReceived(int type, string contents)
    function terminate() {}
    function reply(t, v) { var self = this; Qt.callLater(function () { messageReceived(t, JSON.stringify(v)) }) }
    function sendMessage(type, contents) {
        var b = contents ? JSON.parse(contents) : null
        if (type === 1) {
            reply(100, S.status); reply(101, S.layout); reply(102, S.states); reply(105, S.settings)
            if (Qt.application.arguments.indexOf("--classic") < 0) {
                reply(107, { section: "mode", data: "design" })
                var only = Qt.application.arguments.filter(function (a) { return a.indexOf("--sections=") === 0 })
                var allow = only.length ? only[0].slice(11).split(",") : null
                for (var k in sample.home) if (k !== "mode" && (!allow || allow.indexOf(k) >= 0)) reply(107, { section: k, data: sample.home[k] })
                reply(108, sample.forecast); reply(109, sample.agenda)
            }
        } else if (type === 20) {
            reply(103, { start: b.start, end: b.end, events: S.events(b.start) })
        } else if (type === 10) {
            var st = S.states[b.entity_id]; st.s = st.s === "on" ? "off" : "on"; reply(102, S.states)
        } else console.log("mock: message", type, contents)
    }
}
