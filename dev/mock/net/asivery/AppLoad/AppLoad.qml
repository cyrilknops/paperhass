import QtQuick 2.5
import "sample.js" as S
// Desktop stand-in for the AppLoad endpoint. Answers like the backend with sample data.
QtObject {
    property string applicationID: ""
    signal messageReceived(int type, string contents)
    function terminate() {}
    function reply(t, v) { var self = this; Qt.callLater(function () { messageReceived(t, JSON.stringify(v)) }) }
    function sendMessage(type, contents) {
        var b = contents ? JSON.parse(contents) : null
        if (type === 1) {
            reply(100, S.status); reply(101, S.layout); reply(102, S.states); reply(105, S.settings)
        } else if (type === 20) {
            reply(103, { start: b.start, end: b.end, events: S.events(b.start) })
        } else if (type === 10) {
            var st = S.states[b.entity_id]; st.s = st.s === "on" ? "off" : "on"; reply(102, S.states)
        } else console.log("mock: message", type, contents)
    }
}
