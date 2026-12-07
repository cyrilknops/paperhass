import QtQuick

Item {
    property var card
    height: t.implicitHeight + app.gap
    Text {
        id: t
        anchors.bottom: parent.bottom
        width: parent.width
        text: card ? card.text : ""
        font.pixelSize: app.fontL
        font.bold: true
        elide: Text.ElideRight
    }
}
