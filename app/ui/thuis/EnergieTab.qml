import QtQuick

// Sun, house, grid and battery now, drawn as a still flow (no animation on e-ink).
Item {
    id: et
    readonly property var e: home.energy || []
    function at(i) { return et.e.length > i ? et.e[i] : { value: "–", label: "", icon: "mdi:help" } }
    Repeater {
        model: 4
        Card {
            readonly property var p: [[0.5, 0.18], [0.5, 0.78], [0.14, 0.48], [0.86, 0.48]][index]   // zon, huis, net, batterij
            readonly property var v: et.at([0, 1, 2, 3][index])
            visible: v.set !== false   // not set up in the house config
            width: 420; height: 230
            x: et.width * p[0] - width / 2; y: et.height * p[1] - height / 2
            inverted: index === 1
            Row {
                anchors.centerIn: parent; spacing: 24
                Icon { name: parent.parent.v.icon; size: 80; color: index === 1 ? "white" : app.ink; anchors.verticalCenter: parent.verticalCenter }
                Column {
                    anchors.verticalCenter: parent.verticalCenter
                    Text { text: parent.parent.parent.v.value; font.pixelSize: app.fontXL; font.bold: true; color: index === 1 ? "white" : app.ink }
                    Text { text: parent.parent.parent.v.label; font.pixelSize: app.fontS; color: index === 1 ? app.light : app.grey }
                }
            }
        }
    }
    // connecting lines
    Rectangle { visible: et.at(0).set !== false && et.at(1).set !== false
                x: et.width * 0.5 - 2; y: et.height * 0.18 + 115; width: 4; height: et.height * 0.6 - 230; color: app.ink }
    Rectangle { visible: et.at(2).set !== false && et.at(3).set !== false
                x: et.width * 0.14 + 210; y: et.height * 0.48 - 2; width: et.width * 0.72 - 420; height: 4; color: app.ink }
}
