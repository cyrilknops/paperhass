/*
 * Sample of a custom panel file with a house config block (made-up house).
 */
const APP_VERSION = '2026.11.23';

// ------------------------------------------------------------------ house config
const AREA_NL = { living_room: 'Woonkamer', kitchen: 'Keuken', bedroom: 'Slaapkamer', garage: 'Garage', car: 'Auto' };
const FLOORS = [['main_floor', 'Gelijkvloers'], ['upstairs', 'Boven']];
const HIDE_AREAS = ['car'];
const ROOM_TEMP = { living_room: 'sensor.woonkamer_temperature', kitchen: 'sensor.keuken_temperature', bedroom: 'sensor.slaapkamer_temperature' };
const EXTRA_IN_ROOM = { 'vacuum.matter_robot': ['living_room'] };
const HIDE_ENTITIES = ['switch.pump'];
const ALWAYS_ON = ['light.sample_kaon'];
const KAON_RE = /^KAON\b/i;
const INT_WORDS = ['Zigbee', 'Zigbee', 'Shelly', 'Matter'];
const INT_RE = new RegExp(`\\s+(?:${INT_WORDS.join('|')})(?=\\s|$)`);
const isKaon = (s) => !!s && KAON_RE.test((s.attributes && s.attributes.friendly_name) || '');
const HOUSE_IGNORE = ['switch.sample_203'];
const LIGHT_SWITCHES = ['switch.sample_229'];
const LABELS = { 'switch.sample_251': 'Plafondlicht', 'light.living': 'Plafondspots', 'switch.sample_229': 'Hoofdlicht', 'vacuum.robo': 'Robo' };
const LABEL_RULES = [[/^NAS /, '']];
const RELAY_LIGHTS = [{ name: 'Bed spot', area: 'bedroom', relay: 'switch.bed_relay', lights: ['light.bed_spot'] }];
const RELAY_PARTS = RELAY_LIGHTS.flatMap((r) => [r.relay, ...r.lights]);
const POWER_LIGHTS = [{ name: 'Spiegel', sensor: 'sensor.spiegel_power', area: 'bedroom', min: 1.5 }];
const BOILER = { burner: 'binary_sensor.burner', hwTemp: 'sensor.hot_water' };
const E = {
  weather: 'weather.home', outside: 'sensor.outside_temperature',
  calendars: [['calendar.sample_245', 'Thuis', 'leisteen'], ['calendar.afval', 'Afval', 'eik']],
  pv: 'sensor.pv_power', grid: 'sensor.grid_power', batt: 'sensor.battery_soc', homeLoad: 'sensor.home_power',
  oilPct: 'sensor.oil_pct', oilDays: 'sensor.oil_days', burner: 'binary_sensor.burner',
  zones: [['climate.downstairs', 'Beneden']],
  garage: 'cover.garage', garageStatus: 'sensor.garage_status', door: 'binary_sensor.sample_180',
  basementDoor: 'binary_sensor.sample_122', doorLight: 'switch.sample_203',
};
const GARAGE_STATES = { dicht: ['Dicht', 'mdi:garage-variant'], open: ['Open', 'mdi:garage-open-variant'] };
const EXCLUDE_RE = /adaptive_lighting|_led_/;
const EXCLUDE_PLATFORMS = ['cast'];
const ROBOT = {
  id: 'vacuum.robo', naam: 'Robo', battery: 'sensor.robo_battery', mode: 'select.robo_mode',
  rooms: [['living', 'Living', [2], 'mdi:sofa-outline'], ['alles', 'Alles', null, 'mdi:home-outline']],
  modes: [['dweilen', 'Stofzuigen → dweilen', 'mdi:broom'], ['zuigen', 'Alleen stofzuigen', 'mdi:robot-vacuum']],
  status: { docked: 'In de basis', cleaning: 'Bezig' },
};
const ROOM_DOMAINS = ['light', 'switch', 'fan', 'cover', 'media_player', 'humidifier', 'vacuum'];
const LIGHTLIKE = /licht|light|lamp|spot|led|verlichting/i;
const SNEL = [
  { s: 'script.beneden_uit', n: 'Beneden uit', ic: 'mdi:home-floor-0', telt: true, doel: { 'switch.sample_251': 0, 'light.living': 0 } },
  { s: 'script.tv', n: 'TV-avond', ic: 'mdi:television-classic', sub: 'Keuken uit', als: 'switch.tv', toon: 'uit', doel: { 'switch.sample_251': 0 } },
  { s: 'script.nacht', n: 'Goedenacht', ic: 'mdi:weather-night', telt: true, doel: Object.fromEntries(['switch.sample_251', 'switch.sample_257'].map((e) => [e, 0])) },
  { s: 'script.einde_tv', n: 'Einde TV', ic: 'mdi:television-off', sub: 'TV uit', als: 'switch.tv', toon: 'aan', doel: { 'switch.tv': 0 } },
];
const VIEWS = [['home', 'Thuis', 'mdi:home-variant-outline'], ['kamers', 'Kamers', 'mdi:floor-plan']];
const PANEL = { neverOff: ['switch.sample_242'] };
const WEATHER = { cloudy: ['Bewolkt', 'mdi:weather-cloudy'], fog: ['Mist', 'mdi:weather-fog'] };
const DAYS = ['zondag', 'maandag', 'dinsdag', 'woensdag', 'donderdag', 'vrijdag', 'zaterdag'];
const MONTHS = ['januari', 'februari', 'maart', 'april', 'mei', 'juni', 'juli', 'augustus', 'september', 'oktober', 'november', 'december'];
// a helper that the block may hold; it is never called while the config is read
const cap2 = (s) => document.title + s;

// ------------------------------------------------------------------ helpers
const cap = (s) => s;
class SamplePanel extends HTMLElement {}
customElements.define('sample-panel', SamplePanel);
