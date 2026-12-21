import QtQuick

// Rounded button with optional icon. checked = black.
Rectangle {
    id: p
    property string text: ""
    property string icon: ""
    property bool checked: false
    property bool dark: false          // on a black card
    property int fontSize: app.fontS
    property int pad: 26
    signal clicked
    signal pressAndHold

    readonly property color fg: dark ? (checked ? app.ink : "white") : (checked ? "white" : app.ink)
    implicitHeight: 84
    // Natural width from the full text; when the pill is made narrower, the text ends in "…".
    readonly property int iconSpace: icon !== "" ? fontSize + 8 + (text !== "" ? 12 : 0) : 0
    implicitWidth: iconSpace + (text !== "" ? Math.ceil(tm.advanceWidth) + 2 : 0) + 2 * pad
    width: implicitWidth
    height: implicitHeight
    radius: height / 2
    color: dark ? (checked ? "white" : "transparent") : (checked ? app.ink : "white")
    border.width: 2
    border.color: dark ? "white" : (enabled ? app.ink : app.light)
    opacity: enabled ? 1 : 0.45

    Row {
        id: row
        anchors.centerIn: parent
        spacing: 12
        Icon { visible: p.icon !== ""; name: p.icon; size: p.fontSize + 8; color: p.fg; anchors.verticalCenter: parent.verticalCenter }
        Text {
            id: label
            visible: p.text !== ""; text: p.text; font.pixelSize: p.fontSize; font.bold: true; color: p.fg
            anchors.verticalCenter: parent.verticalCenter
            width: Math.max(0, Math.min(Math.ceil(tm.advanceWidth) + 2, p.width - 2 * p.pad - p.iconSpace))
            elide: Text.ElideRight
        }
    }
    TextMetrics { id: tm; text: p.text; font.pixelSize: p.fontSize; font.bold: true }
    MouseArea { anchors.fill: parent; onClicked: p.clicked(); onPressAndHold: p.pressAndHold() }
}
