import QtQuick 2.5

// Round icon-only button.
Rectangle {
    id: b
    property string icon: ""
    property bool checked: false
    signal clicked
    width: 84; height: 84; radius: 42
    color: checked ? app.ink : "white"
    border.width: 2; border.color: app.ink
    Icon { anchors.centerIn: parent; name: b.icon; size: 44; color: b.checked ? "white" : app.ink }
    MouseArea { anchors.fill: parent; onClicked: b.clicked() }
}
