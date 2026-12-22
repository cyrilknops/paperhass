import QtQuick
import "../components"

// Radiator zones, boiler and oil, then every room with its radiators and aircos.
Item {
    id: kl
    readonly property var k: home.klimaat || ({})
    Pager {
        id: pager
        anchors.fill: parent
        contentHeight: col.height + 20
        Column {
            id: col
            width: pager.width - app.target - app.gap
            spacing: 22
            Row {
                spacing: 18
                Card {
                    visible: kl.k.boiler_set !== false
                    width: (col.width - 18) / 2; height: 190
                    Row {
                        anchors { fill: parent; margins: 28 }
                        spacing: 30
                        Icon { name: "mdi:water-boiler"; size: 64; anchors.verticalCenter: parent.verticalCenter }
                        Column {
                            anchors.verticalCenter: parent.verticalCenter
                            Text { text: app.tr(kl.k.boiler && kl.k.boiler.burner ? "burner_on" : "burner_off"); font.pixelSize: app.fontM; font.bold: true }
                            Text { text: kl.k.boiler ? [app.tr("boiler") + (kl.k.boiler.boiler || "–"), app.tr("flow") + (kl.k.boiler.flow || "–"), app.tr("hot_water") + (kl.k.boiler.hot_water || "–")].join(" · ") : ""; font.pixelSize: app.fontXS; color: app.grey }
                        }
                    }
                }
                Card {
                    visible: kl.k.oil_set !== false
                    width: (col.width - 18) / 2; height: 190
                    Row {
                        anchors { fill: parent; margins: 28 }
                        spacing: 30
                        Icon { name: "mdi:oil"; size: 64; anchors.verticalCenter: parent.verticalCenter }
                        Column {
                            anchors.verticalCenter: parent.verticalCenter
                            Text { text: app.tr("oil") + (kl.k.oil && kl.k.oil.pct ? kl.k.oil.pct : "–"); font.pixelSize: app.fontM; font.bold: true }
                            Text { text: kl.k.oil ? [kl.k.oil.level, kl.k.oil.days ? app.tr("left") + kl.k.oil.days : null].filter(function (x) { return x }).join(" · ") : ""; font.pixelSize: app.fontXS; color: app.grey }
                        }
                    }
                }
            }
            Text { visible: (kl.k.zones || []).length > 0; text: app.tr("zones"); font.pixelSize: app.fontM; font.bold: true }
            Grid {
                id: zg
                columns: 2; spacing: 18; width: col.width
                Repeater { model: kl.k.zones || []; ClimateRow { width: (zg.width - 18) / 2; c: modelData } }
            }
            Repeater {
                model: kl.k.rooms || []
                Column {
                    width: col.width; spacing: 12
                    Text { text: modelData.name + (modelData.temp ? "  ·  " + modelData.temp : ""); font.pixelSize: app.fontM; font.bold: true }
                    Grid {
                        id: rg
                        columns: 2; spacing: 18; width: col.width
                        Repeater { model: modelData.climates; ClimateRow { width: (rg.width - 18) / 2; c: modelData } }
                    }
                }
            }
        }
    }
}
