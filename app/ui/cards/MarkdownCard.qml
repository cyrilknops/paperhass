import QtQuick 2.5
import "../components"

CardFrame {
    property var card
    title: card && card.title ? card.title : ""
    Text {
        width: parent.width
        wrapMode: Text.Wrap
        textFormat: Text.PlainText
        font.pixelSize: app.fontS
        text: card ? card.text : ""
    }
}
