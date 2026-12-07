import QtQuick 2.5

// Text field that works with the PaperHass on-screen keyboard.
Rectangle {
    id: f
    property alias text: input.text
    property string placeholder: ""
    property bool multiline: false
    width: parent ? parent.width : 400
    height: multiline ? app.target * 2 : app.target
    border.width: input.activeFocus ? 4 : 2
    border.color: app.ink
    radius: 8

    TextEdit {
        id: input
        anchors { fill: parent; margins: app.gap }
        font.pixelSize: app.fontM
        wrapMode: TextEdit.Wrap
        verticalAlignment: f.multiline ? TextEdit.AlignTop : TextEdit.AlignVCenter
        color: app.ink
        clip: true
        onActiveFocusChanged: if (activeFocus) app.kbTarget = input; else if (app.kbTarget === input) app.kbTarget = null
        Keys.onReturnPressed: (event) => { if (!f.multiline) { event.accepted = true; input.focus = false } else event.accepted = false }
    }
    Text {
        anchors { fill: input }
        verticalAlignment: input.verticalAlignment
        visible: input.text === ""
        text: f.placeholder
        color: app.grey
        font.pixelSize: app.fontM
    }
    MouseArea { anchors.fill: parent; onClicked: input.forceActiveFocus() }
}
