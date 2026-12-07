import QtQuick 2.5
Item {
    property alias appItem: loader.item
    Loader { id: loader; anchors.fill: parent; source: "../app/ui/main.qml" }
}
