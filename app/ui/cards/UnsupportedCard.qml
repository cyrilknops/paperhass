import QtQuick 2.5

Rectangle {
    property var card
    height: app.target
    radius: 12
    border.width: 2
    border.color: app.light
    color: "white"
    Text {
        anchors { fill: parent; margins: app.gap }
        verticalAlignment: Text.AlignVCenter
        elide: Text.ElideRight
        color: app.grey
        font.pixelSize: app.fontS
        text: (card && card.title ? card.title + " · " : "") + "not supported: " + (card ? (card.card_type || card.type) : "")
    }
}
