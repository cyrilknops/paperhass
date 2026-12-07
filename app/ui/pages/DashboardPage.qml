import QtQuick 2.5
import "../components"
import "../cards"

Item {
    id: dp
    property int viewIndex: 0
    readonly property var views: app.layout ? app.layout.views : []
    readonly property var view: views.length > 0 ? views[Math.min(viewIndex, views.length - 1)] : null
    readonly property var cards: view ? view.cards : []
    readonly property int colCount: width > 1200 ? 2 : 1

    // view tabs
    Flow {
        id: tabs
        visible: dp.views.length > 1
        anchors { top: parent.top; left: parent.left; right: parent.right; margins: app.pad }
        spacing: app.gap / 2
        Repeater {
            model: dp.views
            Btn { text: modelData.title; checked: index === dp.viewIndex; onClicked: dp.viewIndex = index }
        }
    }

    Text {
        visible: !app.layout && app.status.state !== "no_config"
        anchors.centerIn: parent
        text: app.status.state === "connected" ? "No dashboard loaded" : "Waiting for Home Assistant…"
        font.pixelSize: app.fontM; color: app.grey
    }

    Pager {
        id: pager
        anchors { top: tabs.visible ? tabs.bottom : parent.top; left: parent.left; right: parent.right; bottom: parent.bottom; margins: app.pad }
        contentHeight: Math.max(colA.height, colB.height) + app.pad

        // Two columns: even cards left, odd cards right (masonry-like, stable order).
        Column {
            id: colA
            width: dp.colCount === 2 ? (pager.width - app.target - 2 * app.gap) / 2 : pager.width - app.target - app.gap
            spacing: app.gap
            Repeater {
                model: dp.cards
                CardLoader { card: (dp.colCount === 1 || index % 2 === 0) ? modelData : null; width: colA.width; visible: card !== null }
            }
        }
        Column {
            id: colB
            x: colA.width + app.gap
            width: colA.width
            spacing: app.gap
            visible: dp.colCount === 2
            Repeater {
                model: dp.colCount === 2 ? dp.cards : []
                CardLoader { card: index % 2 === 1 ? modelData : null; width: colB.width; visible: card !== null }
            }
        }
    }
}
