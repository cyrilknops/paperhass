import QtQuick 2.5

// vertical-stack, horizontal-stack and sections.
Column {
    id: st
    property var card
    readonly property bool horizontal: card && card.direction === "horizontal"
    readonly property var kids: card ? card.cards : []
    spacing: app.gap / 2

    Text {
        visible: !!(st.card && st.card.title)
        text: st.card && st.card.title ? st.card.title : ""
        font.pixelSize: app.fontL; font.bold: true
    }
    // vertical
    Repeater {
        model: st.horizontal ? [] : st.kids
        CardLoader { card: modelData; width: st.width }
    }
    // horizontal
    Row {
        visible: st.horizontal
        spacing: app.gap / 2
        Repeater {
            model: st.horizontal ? st.kids : []
            CardLoader {
                card: modelData
                width: (st.width - (st.kids.length - 1) * app.gap / 2) / Math.max(1, st.kids.length)
            }
        }
    }
}
