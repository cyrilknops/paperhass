import QtQuick 2.5
import "../components"

CardFrame {
    property var card
    title: card && card.title ? card.title : ""
    Repeater {
        model: card ? card.rows : []
        EntityRow { entity: modelData.entity; override: modelData.name || "" }
    }
}
