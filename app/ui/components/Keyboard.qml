import QtQuick 2.5

// Simple on-screen keyboard for the tablet. Writes into app.kbTarget (a TextEdit).
Rectangle {
    id: kb
    height: grid.implicitHeight + 2 * app.gap
    color: app.light
    property bool shift: false
    property bool numbers: false
    property bool azerty: false

    readonly property var letters: azerty
        ? [["a","z","e","r","t","y","u","i","o","p"], ["q","s","d","f","g","h","j","k","l","m"], ["w","x","c","v","b","n",",","."]]
        : [["q","w","e","r","t","y","u","i","o","p"], ["a","s","d","f","g","h","j","k","l"], ["z","x","c","v","b","n","m",",","."]]
    readonly property var digits: [["1","2","3","4","5","6","7","8","9","0"], ["-","/",":",";","(",")","€","&","@","\""], ["'","?","!","#","%","+","=","_"]]
    readonly property var rows: numbers ? digits : letters

    function put(t) {
        var e = app.kbTarget
        if (!e) return
        e.insert(e.cursorPosition, shift ? t.toUpperCase() : t)
        if (shift) shift = false
    }
    function back() {
        var e = app.kbTarget
        if (e && e.cursorPosition > 0) e.remove(e.cursorPosition - 1, e.cursorPosition)
    }

    MouseArea { anchors.fill: parent } // keep taps from reaching the page

    Column {
        id: grid
        anchors { top: parent.top; topMargin: app.gap; horizontalCenter: parent.horizontalCenter }
        spacing: app.gap / 2
        Repeater {
            model: kb.rows
            Row {
                anchors.horizontalCenter: parent.horizontalCenter
                spacing: app.gap / 2
                Repeater {
                    model: modelData
                    Btn { width: 118; text: kb.shift ? modelData.toUpperCase() : modelData; fontSize: app.fontM; onClicked: kb.put(modelData) }
                }
            }
        }
        Row {
            anchors.horizontalCenter: parent.horizontalCenter
            spacing: app.gap / 2
            Btn { width: 150; text: "⇧"; checked: kb.shift; onClicked: kb.shift = !kb.shift }
            Btn { width: 150; text: kb.numbers ? "abc" : "123"; onClicked: kb.numbers = !kb.numbers }
            Btn { width: 150; text: kb.azerty ? "AZ" : "QW"; onClicked: kb.azerty = !kb.azerty }
            Btn { width: 420; text: "space"; onClicked: kb.put(" ") }
            Btn { width: 150; text: "⌫"; onClicked: kb.back() }
            Btn { width: 200; text: "Done"; checked: true; onClicked: { if (app.kbTarget) app.kbTarget.focus = false; app.kbTarget = null } }
        }
    }
}
