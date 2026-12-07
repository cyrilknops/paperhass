import QtQuick 2.5
import "../Util.js" as U
import "../components"

Rectangle {
    color: "white"
    Column {
        anchors { fill: parent; margins: 2 * app.pad }
        spacing: app.gap
        Text { text: "Set up PaperHass"; font.pixelSize: app.fontL; font.bold: true }
        Text {
            width: parent.width; wrapMode: Text.Wrap; font.pixelSize: app.fontS
            text: "There is no valid configuration file.\n\n"
                + "On your computer, run:\n    ./scripts/install.sh <tablet-ip>\n"
                + "The script asks for the Home Assistant URL, the token and the dashboard, and writes the file.\n\n"
                + "Or write /home/root/.config/paperhass/config.toml yourself (see README), then tap Reload.\n\n"
                + "Detail: " + (app.status.message || "")
        }
        Btn { text: "Reload"; onClicked: app.send(U.F_REFRESH) }
    }
}
