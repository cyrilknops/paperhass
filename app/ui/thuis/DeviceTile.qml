import QtQuick

// One device in a room: icon, name, state. Tap toggles; hold a light for brightness.
Rectangle {
    id: dt
    property var d: ({})
    readonly property bool on: app.on(d.entity, d.on)   // optimistic: the new state right after a tap
    readonly property bool waiting: d.entity in app.pending
    readonly property bool tappable: !d.locked && ["light", "switch", "fan", "cover", "humidifier", "media_player", "vacuum", "input_boolean"].indexOf(d.domain) >= 0
    height: 132; radius: 20
    color: dt.on ? app.ink : "white"
    border.width: 2; border.color: tappable ? app.ink : app.light
    Icon { id: ic; x: 22; anchors.verticalCenter: parent.verticalCenter; name: dt.d.icon || "mdi:circle-outline"; size: 52; color: dt.on ? "white" : app.ink }
    Column {
        anchors { left: ic.right; leftMargin: 18; right: parent.right; rightMargin: 16; verticalCenter: parent.verticalCenter }
        Text { width: parent.width; elide: Text.ElideRight; text: dt.d.name || ""; font.pixelSize: app.fontS; font.bold: true; color: dt.on ? "white" : app.ink }
        Text { width: parent.width; elide: Text.ElideRight; text: (dt.waiting ? app.tr(dt.on ? "on" : "off") : (dt.d.text || "")) + (dt.d.locked ? app.tr("stays_on") : ""); font.pixelSize: app.fontXS; color: dt.on ? app.light : app.grey }
    }
    MouseArea {
        anchors.fill: parent
        enabled: dt.tappable
        onClicked: app.toggle(dt.d.entity, dt.d.on)
        onPressAndHold: if (dt.d.domain === "light") lightPanel.open(dt.d.entity, dt.d.name)
    }
}
