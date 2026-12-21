// Made by PaperHass Dashboard 0.1.0 (cyrilknops/paperhass-dashboard), builder.build() with sample options.
// PaperHass Dashboard 0.1.0: the house config for PaperHass, made from the integration's options.
// Made by Home Assistant on each request; change it in Settings > Devices & services > PaperHass Dashboard.
const APP_VERSION = "paperhass-dashboard 0.1.0";
// ------------------------------------------------------------------ house config
const LANG = "en";
const E = {"weather": "weather.home", "outside": "sensor.outside_temperature", "calendars": [["calendar.family", "Family", ""]], "grid": "sensor.grid_power", "batt": "sensor.battery_level", "battPower": "sensor.battery_power", "door": "binary_sensor.front", "doors": [["binary_sensor.front", "Front door"], ["binary_sensor.back", "Back door"]]};
const LABELS = {};
const LABEL_RULES = [];
const AREA_NL = {};
const FLOORS = null;
const HIDE_AREAS = [];
const ROOM_TEMP = {"bedroom": "sensor.slaapkamer_temperature"};
const EXTRA_IN_ROOM = {};
const HIDE_ENTITIES = [];
const ALWAYS_ON = [];
const HOUSE_IGNORE = [];
const LIGHT_SWITCHES = [];
const RELAY_LIGHTS = [];
const POWER_LIGHTS = [];
const BOILER = {};
const GARAGE_STATES = {};
const EXCLUDE_PLATFORMS = ["fully_kiosk", "browser_mod"];
const ROBOT = {"id": "vacuum.robo", "naam": "Robo", "battery": "sensor.robo_battery", "status": {"cleaning": "Cleaning", "returning": "Going back to the dock", "docked": "Docked", "charging": "Charging", "idle": "Idle", "paused": "Paused", "error": "Error"}, "rooms": [["all", "Whole house", null, "mdi:home-outline"]], "modes": []};
const ROOM_DOMAINS = ["light", "switch", "fan", "cover", "media_player", "humidifier", "vacuum"];
const SNEL = [{"s": "script.all_off", "n": "All off", "ic": "mdi:power"}];
const WEATHER = {"clear-night": ["Clear", "mdi:weather-night"], "cloudy": ["Cloudy", "mdi:weather-cloudy"], "fog": ["Fog", "mdi:weather-fog"], "hail": ["Hail", "mdi:weather-hail"], "lightning": ["Thunderstorm", "mdi:weather-lightning"], "lightning-rainy": ["Thunder and rain", "mdi:weather-lightning-rainy"], "partlycloudy": ["Partly cloudy", "mdi:weather-partly-cloudy"], "pouring": ["Pouring rain", "mdi:weather-pouring"], "rainy": ["Rain", "mdi:weather-rainy"], "snowy": ["Snow", "mdi:weather-snowy"], "snowy-rainy": ["Sleet", "mdi:weather-snowy-rainy"], "sunny": ["Sunny", "mdi:weather-sunny"], "windy": ["Windy", "mdi:weather-windy"], "windy-variant": ["Windy", "mdi:weather-windy-variant"], "exceptional": ["Exceptional", "mdi:alert-circle-outline"]};
const DAYS = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
const MONTHS = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
const INT_WORDS = ["Tuya Local", "Android TV", "Fully Kiosk", "Browser Mod", "HomeWizard", "SwitchBot", "ESPHome", "HomeKit", "Zigbee", "Matter", "Shelly", "Tuya", "WLED", "Hue", "Z-Wave"];
const PANEL = {"neverOff": []};
const LIGHTLIKE = new RegExp("light|lamp|spot|led|licht|verlichting", 'i');
// ------------------------------------------------------------------ helpers
