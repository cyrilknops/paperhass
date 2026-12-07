import QtQuick 2.5

// Large e-ink button. `checked` inverts it.
Rectangle {
    id: b
    property string text: ""
    property bool checked: false
    property int fontSize: app.fontS
    signal clicked

    implicitWidth: Math.max(app.target * 1.6, label.implicitWidth + 2 * app.pad)
    implicitHeight: app.target
    width: implicitWidth
    height: implicitHeight
    color: checked && enabled ? app.ink : "white"
    border.width: 3
    border.color: enabled ? app.ink : app.light
    radius: 10

    Text {
        id: label
        anchors.centerIn: parent
        text: b.text
        font.pixelSize: b.fontSize
        font.bold: true
        color: !b.enabled ? app.grey : (b.checked ? "white" : app.ink)
    }
    MouseArea { anchors.fill: parent; onClicked: b.clicked() }
}
