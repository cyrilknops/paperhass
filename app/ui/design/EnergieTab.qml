import QtQuick

// Sun on top, grid left, house right, battery below, each joined to the middle: a still flow (no animation on e-ink).
// Data order from the backend: 0 sun, 1 house, 2 grid, 3 battery; "set": false hides a card and its line.
Item {
    id: et
    readonly property var e: home.energy || []
    function at(i) { return et.e.length > i ? et.e[i] : { value: "–", label: "", icon: "mdi:help", set: false } }
    function shown(i) { return et.at(i).set !== false }
    // card centres as a share of the page: sun, house, grid, battery
    readonly property var pos: [[0.5, 0.18], [0.86, 0.48], [0.14, 0.48], [0.5, 0.78]]
    readonly property int cw: 420
    readonly property int ch: 230
    readonly property real mx: width * 0.5
    readonly property real my: height * 0.48

    // lines from each card to the middle (drawn first, under the cards)
    Rectangle { visible: et.shown(0); x: et.mx - 2; y: et.height * 0.18 + et.ch / 2; width: 4; height: Math.max(0, et.my - y); color: app.ink }
    Rectangle { visible: et.shown(3); x: et.mx - 2; y: et.my; width: 4; height: Math.max(0, et.height * 0.78 - et.ch / 2 - et.my); color: app.ink }
    Rectangle { visible: et.shown(2); x: et.width * 0.14 + et.cw / 2; y: et.my - 2; width: Math.max(0, et.mx - x); height: 4; color: app.ink }
    Rectangle { visible: et.shown(1); x: et.mx; y: et.my - 2; width: Math.max(0, et.width * 0.86 - et.cw / 2 - et.mx); height: 4; color: app.ink }
    Rectangle { visible: et.shown(0) || et.shown(1) || et.shown(2) || et.shown(3); x: et.mx - 9; y: et.my - 9; width: 18; height: 18; radius: 9; color: app.ink }

    Repeater {
        model: 4
        Card {
            id: card
            readonly property var p: et.pos[index]
            readonly property var v: et.at(index)
            readonly property bool dark: index === 1   // the house
            visible: et.shown(index)
            width: et.cw; height: et.ch
            x: et.width * p[0] - width / 2; y: et.height * p[1] - height / 2
            inverted: dark
            Row {
                anchors.centerIn: parent; spacing: 24
                Icon { name: card.v.icon; size: 80; color: card.dark ? "white" : app.ink; anchors.verticalCenter: parent.verticalCenter }
                Column {
                    anchors.verticalCenter: parent.verticalCenter
                    Text { text: card.v.value; font.pixelSize: app.fontXL; font.bold: true; color: card.dark ? "white" : app.ink }
                    Text { text: card.v.label; font.pixelSize: app.fontS; color: card.dark ? app.light : app.grey }
                    // battery: charging / discharging power
                    Text { visible: !!card.v.sub; text: card.v.sub || ""; font.pixelSize: app.fontXS; color: card.dark ? app.light : app.grey }
                }
            }
        }
    }
}
