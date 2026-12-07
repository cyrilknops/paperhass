import QtQuick 2.5

// White card with a thin black frame, like the Thuis cards (without colour).
Rectangle {
    property bool inverted: false
    color: inverted ? app.ink : "white"
    border.width: 2
    border.color: app.ink
    radius: 22
}
