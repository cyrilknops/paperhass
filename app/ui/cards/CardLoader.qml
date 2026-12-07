import QtQuick 2.5

// Chooses the QML file for a card model from the backend (see backend/src/ha/lovelace.rs).
Loader {
    id: l
    property var card: null
    readonly property var files: ({
        entities: "EntitiesCard.qml", glance: "GlanceCard.qml", tile: "TileCard.qml", button: "ButtonCard.qml",
        light: "TileCard.qml", sensor: "SensorCard.qml", thermostat: "ThermostatCard.qml", weather: "SensorCard.qml",
        calendar: "CalendarCard.qml", heading: "HeadingCard.qml", markdown: "MarkdownCard.qml",
        stack: "StackCard.qml", grid: "GridCard.qml", unsupported: "UnsupportedCard.qml"
    })
    source: card ? Qt.resolvedUrl(files[card.type] || "UnsupportedCard.qml") : ""
    onLoaded: {
        item.card = Qt.binding(function () { return l.card })
        item.width = Qt.binding(function () { return l.width })
    }
}
