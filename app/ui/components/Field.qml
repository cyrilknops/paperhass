import QtQuick
import "../Mdi.js" as Mdi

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
        objectName: "fieldInput"
        anchors { fill: parent; margins: app.gap; rightMargin: clear.visible ? clear.width : app.gap }
        font.pixelSize: app.fontM
        wrapMode: TextEdit.Wrap
        verticalAlignment: f.multiline ? TextEdit.AlignTop : TextEdit.AlignVCenter
        color: app.ink
        clip: true
        // With the PaperHass keyboard the field is read-only for Qt: then it does not ask the system
        // for its input method, so the reMarkable keyboard stays closed. Our keyboard (and a Type
        // Folio, below) still write into it with insert()/remove().
        readOnly: app.ownKeyboard
        cursorVisible: activeFocus
        onActiveFocusChanged: {
            if (activeFocus) app.kbTarget = input
            else { if (app.kbTarget === input) app.kbTarget = null; Qt.inputMethod.hide() }
        }
        Keys.onReturnPressed: (event) => {
            if (!f.multiline) { event.accepted = true; app.closeKeyboard() }
            else if (input.readOnly) { event.accepted = true; input.insert(input.cursorPosition, "\n") }
            else event.accepted = false
        }
        // a hardware keyboard while the field is read-only
        Keys.onPressed: (event) => {
            if (!input.readOnly) return
            var p = input.cursorPosition
            if (event.key === Qt.Key_Backspace) { if (p > 0) input.remove(p - 1, p) }
            else if (event.key === Qt.Key_Delete) { if (p < input.length) input.remove(p, p + 1) }
            else if (event.key === Qt.Key_Left) input.cursorPosition = Math.max(0, p - 1)
            else if (event.key === Qt.Key_Right) input.cursorPosition = Math.min(input.length, p + 1)
            else if (event.key === Qt.Key_Escape) app.closeKeyboard()
            else if (event.text !== "" && event.text >= " ") input.insert(p, event.text)
            else return
            event.accepted = true
        }
    }
    Text {
        anchors { fill: input }
        verticalAlignment: input.verticalAlignment
        visible: input.text === ""
        text: f.placeholder
        color: app.grey
        font.pixelSize: app.fontM
    }
    MouseArea {
        anchors { fill: parent; rightMargin: clear.visible ? clear.width : 0 }
        onClicked: (mouse) => {
            input.forceActiveFocus()
            var pos = input.mapFromItem(this, mouse.x, mouse.y)
            input.cursorPosition = input.positionAt(pos.x, pos.y)
        }
    }
    // clear the field
    Text {
        id: clear
        visible: input.text !== ""
        anchors { right: parent.right; verticalCenter: f.multiline ? undefined : parent.verticalCenter; top: f.multiline ? parent.top : undefined }
        width: app.target; height: app.target
        horizontalAlignment: Text.AlignHCenter; verticalAlignment: Text.AlignVCenter
        font.family: app.iconFont; font.pixelSize: app.fontM; color: app.grey
        text: Mdi.glyph("mdi:close-circle")
        MouseArea { anchors.fill: parent; onClicked: { input.text = ""; input.forceActiveFocus() } }
    }
}
