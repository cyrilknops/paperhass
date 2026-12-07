import QtQuick 2.5

// Bordered card with optional title. Put content in `body`.
Rectangle {
    id: f
    property string title: ""
    default property alias body: inner.data
    width: parent ? parent.width : 400
    height: col.implicitHeight + 2 * app.pad
    color: "white"
    border.width: 2
    border.color: app.ink
    radius: 12

    Column {
        id: col
        x: app.pad; y: app.pad
        width: f.width - 2 * app.pad
        spacing: app.gap / 2
        Text {
            visible: f.title !== ""
            width: parent.width
            text: f.title
            font.pixelSize: app.fontM
            font.bold: true
            elide: Text.ElideRight
            color: app.ink
        }
        Column { id: inner; width: parent.width; spacing: app.gap / 2 }
    }
}
