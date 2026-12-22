.pragma library
// Texts of the Dashboard design drawn by the QML itself, in English and Dutch.
// The language comes from the backend (section "lang", from LANG in the house config); default Dutch.

var T = {
    greet_night: ["Good night", "Goedenacht"],
    greet_morning: ["Good morning", "Goedemorgen"],
    greet_afternoon: ["Good afternoon", "Goedemiddag"],
    greet_evening: ["Good evening", "Goedenavond"],
    outside: [" outside", " buiten"],
    and: [" and ", " en "],
    light_on: [" light on", " lamp aan"],
    lights_on: [" lights on", " lampen aan"],
    n_on: [" on", " aan"],
    burner_on: ["Burner on", "Brander aan"],
    burner_off: ["Burner off", "Brander uit"],
    boiler: ["Boiler ", "Ketel "],
    flow: ["flow ", "aanvoer "],
    hot_water: ["hot water ", "warm water "],
    oil: ["Heating oil ", "Mazout "],
    left: ["", "nog "],
    zones: ["Zones", "Zones"],
    rooms: ["Rooms", "Kamers"],
    no_devices: ["No devices in this room", "Geen toestellen in deze kamer"],
    quick: ["Quick buttons", "Snelknoppen"],
    garage: ["Garage door", "Garagepoort"],
    door_light_hint: ["Door light · tap to switch", "Voordeur licht · tik om te schakelen"],
    on: ["On", "Aan"],
    off: ["Off", "Uit"],
    doors: ["Doors", "Deuren"],
    no_events: ["No events", "Geen afspraken"],
    tab_home: ["Home", "Thuis"],
    tab_rooms: ["Rooms", "Kamers"],
    tab_climate: ["Climate", "Klimaat"],
    tab_energy: ["Energy", "Energie"],
    tab_security: ["Security", "Veiligheid"],
    tab_agenda: ["Agenda", "Agenda"],
    updated: ["Updated ", "Bijgewerkt "],
    error: ["Error: ", "Fout: "],
    no_config: ["No configuration", "Geen configuratie"],
    connecting: ["Connecting…", "Verbinden…"],
    just_now: ["just now", "zonet"],
    min_ago: [" min ago", " min geleden"],
    never: ["never", "nooit"],
    stays_on: [" · stays on", " · blijft aan"],
    m_off: ["Off", "Uit"],
    m_heat: ["Heat", "Warm"],
    m_cool: ["Cool", "Koel"],
    m_auto: ["Auto", "Auto"],
    m_dry: ["Dry", "Droog"],
    m_fan_only: ["Fan", "Ventilator"],
}

var DAYS = [["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"],
            ["zondag", "maandag", "dinsdag", "woensdag", "donderdag", "vrijdag", "zaterdag"]]
var MONTHS = [["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"],
              ["januari", "februari", "maart", "april", "mei", "juni", "juli", "augustus", "september", "oktober", "november", "december"]]

function days(lang) { return DAYS[lang === "en" ? 0 : 1] }
function months(lang) { return MONTHS[lang === "en" ? 0 : 1] }

function t(lang, key) {
    var row = T[key]
    if (!row) return key
    return lang === "en" ? row[0] : row[1]
}
