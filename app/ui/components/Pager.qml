import QtQuick 2.5

// Scroll area for e-ink: drag works, but the ▲/▼ buttons move one page at a time
// (one clean screen refresh instead of many partial ones).
Item {
    id: pg
    default property alias content: inner.data
    property alias contentHeight: flick.contentHeight
    property alias contentY: flick.contentY

    Flickable {
        id: flick
        anchors { fill: parent; rightMargin: nav.width + app.gap }
        contentWidth: width
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        flickDeceleration: 20000
        maximumFlickVelocity: 1
        Item { id: inner; width: flick.width; height: flick.contentHeight }
    }
    Column {
        id: nav
        visible: flick.contentHeight > flick.height
        anchors { right: parent.right; rightMargin: app.gap / 2; verticalCenter: parent.verticalCenter }
        spacing: app.gap
        Btn {
            width: app.target * 0.8; height: app.target * 1.6; text: "▲"
            enabled: flick.contentY > 0
            onClicked: flick.contentY = Math.max(0, flick.contentY - flick.height * 0.9)
        }
        Btn {
            width: app.target * 0.8; height: app.target * 1.6; text: "▼"
            enabled: flick.contentY < flick.contentHeight - flick.height
            onClicked: flick.contentY = Math.min(flick.contentHeight - flick.height, flick.contentY + flick.height * 0.9)
        }
    }
}
