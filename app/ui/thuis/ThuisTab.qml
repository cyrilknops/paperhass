import QtQuick

// Home screen: status + room · snelknoppen + vacuum robot · weather + agenda; energy strip below the first two.
Item {
    id: tt
    readonly property int gap: 24
    readonly property int col1: Math.round(width * 0.27)
    readonly property int col2: Math.round(width * 0.375)
    FactList { id: facts; x: 0; y: 0; width: tt.col1 }
    RoomCard { x: 0; y: facts.height + tt.gap; width: tt.col1; height: energy.y - y - tt.gap }
    SnelGrid { id: snel; x: tt.col1 + tt.gap; y: 0; width: tt.col2 }
    RobotCard { x: snel.x; y: snel.height + tt.gap; width: tt.col2; height: energy.y - y - tt.gap }
    WeatherAgenda { x: tt.col1 + tt.col2 + 2 * tt.gap; y: 0; width: tt.width - x; height: tt.height }
    EnergyStrip { id: energy; x: 0; width: tt.col1 + tt.col2 + tt.gap; height: 140; y: tt.height - height }
}
