import QtQuick
import "../Mdi.js" as Mdi

// Large e-ink button. `checked` inverts it. `icon`: an mdi name drawn before the text (from the icon font,
// so it shows on the tablet too; the tablet's text font has no arrows like ↻).
Rectangle {
    id: b
    property string text: ""
    property string icon: ""
    property bool checked: false
    property int fontSize: app.fontS
    signal clicked

    implicitWidth: Math.max(app.target * 1.6, content.implicitWidth + 2 * app.pad)
    implicitHeight: app.target
    width: implicitWidth
    height: implicitHeight
    color: checked && enabled ? app.ink : "white"
    border.width: 3
    border.color: enabled ? app.ink : app.light
    radius: 10

    Row {
        id: content
        anchors.centerIn: parent
        spacing: 12
        Text {
            visible: b.icon !== ""
            anchors.verticalCenter: parent.verticalCenter
            text: Mdi.glyph(b.icon)
            font.family: app.iconFont
            font.pixelSize: b.fontSize + 8
            color: label.color
        }
        Text {
            id: label
            visible: b.text !== ""
            anchors.verticalCenter: parent.verticalCenter
            text: b.text
            font.pixelSize: b.fontSize
            font.bold: true
            color: !b.enabled ? app.grey : (b.checked ? "white" : app.ink)
        }
    }
    MouseArea { anchors.fill: parent; onClicked: b.clicked() }
}
