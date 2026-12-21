import QtQuick

// Radiator or airco: name, state text, − target +, and airco modes.
Rectangle {
    id: cr
    property var c: ({})
    height: col.implicitHeight + 36
    radius: 20; color: "white"; border.width: 2; border.color: c.heating || c.cooling ? app.ink : app.light
    Column {
        id: col
        x: 22; y: 18; width: parent.width - 44
        spacing: 14
        Item {
            width: parent.width; height: 84
            Icon { id: ic; name: cr.c.icon || "mdi:radiator"; size: 52; anchors.verticalCenter: parent.verticalCenter }
            Column {
                anchors { left: ic.right; leftMargin: 18; right: step.left; rightMargin: 12; verticalCenter: parent.verticalCenter }
                Text { width: parent.width; elide: Text.ElideRight; text: cr.c.name || ""; font.pixelSize: app.fontS; font.bold: true }
                Text { width: parent.width; elide: Text.ElideRight; text: cr.c.text || ""; font.pixelSize: app.fontXS; color: app.grey }
            }
            Row {
                id: step
                visible: cr.c.state !== "off" && cr.c.target !== null && cr.c.target !== undefined
                anchors { right: parent.right; verticalCenter: parent.verticalCenter }
                spacing: 10
                Pill { icon: "mdi:minus"; width: 84; onClicked: app.stepClimate(cr.c, -1) }
                Text { width: 120; horizontalAlignment: Text.AlignHCenter; anchors.verticalCenter: parent.verticalCenter; text: cr.c.target_text || ""; font.pixelSize: app.fontM; font.bold: true }
                Pill { icon: "mdi:plus"; width: 84; onClicked: app.stepClimate(cr.c, 1) }
            }
        }
        Row {
            visible: cr.c.airco === true
            spacing: 10
            Repeater {
                model: [["off", app.tr("m_off"), "mdi:power"], ["heat", app.tr("m_heat"), "mdi:fire"], ["cool", app.tr("m_cool"), "mdi:snowflake"], ["heat_cool", app.tr("m_auto"), "mdi:thermostat-auto"]].filter(function (m) { return (cr.c.modes || []).indexOf(m[0]) >= 0 })
                Pill { text: modelData[1]; icon: modelData[2]; fontSize: app.fontXS; height: 72; pad: 18; checked: cr.c.state === modelData[0]
                       onClicked: app.call("climate", "set_hvac_mode", { hvac_mode: modelData[0] }, { entity_id: cr.c.entity }) }
            }
        }
    }
}
