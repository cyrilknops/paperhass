import QtQuick
Item {
    property alias appItem: loader.item
    Loader { id: loader; anchors.fill: parent; source: "../app/ui/main.qml" }
}
