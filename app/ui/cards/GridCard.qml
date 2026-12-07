import QtQuick 2.5

Column {
    id: g
    property var card
    readonly property int cols: card ? Math.min(card.columns, 3) : 2
    spacing: app.gap / 2
    Text {
        visible: !!(g.card && g.card.title)
        text: g.card && g.card.title ? g.card.title : ""
        font.pixelSize: app.fontM; font.bold: true
    }
    Grid {
        columns: g.cols
        spacing: app.gap / 2
        Repeater {
            model: g.card ? g.card.cards : []
            CardLoader { card: modelData; width: (g.width - (g.cols - 1) * app.gap / 2) / g.cols }
        }
    }
}
