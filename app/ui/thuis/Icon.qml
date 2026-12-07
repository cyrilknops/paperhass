import QtQuick 2.5
import "../Mdi.js" as Mdi

// Material Design icon by HA name ("mdi:lightbulb").
Text {
    property string name: ""
    property int size: 40
    font.family: app.iconFont
    font.pixelSize: size
    text: Mdi.glyph(name)
    color: app.ink
    verticalAlignment: Text.AlignVCenter
    horizontalAlignment: Text.AlignHCenter
}
