.pragma library
var status = { state: "connected", message: "", last_update: Date.now() - 20000, ha_version: "2026.12.1" }
var layout = { title: "Tablet", views: [
  { title: "Home", cards: [
    { type: "stack", direction: "vertical", title: "Living room", cards: [
      { type: "tile", entity: "light.living", name: null },
      { type: "tile", entity: "light.reading", name: "Reading lamp" } ] },
    { type: "thermostat", entity: "climate.living", name: null },
    { type: "entities", title: "Kitchen", rows: [ { entity: "light.kitchen" }, { entity: "switch.coffee", name: "Coffee machine" }, { entity: "cover.kitchen" } ] },
    { type: "glance", title: "Outside", columns: 3, rows: [ { entity: "sensor.outside_temperature", name: "Temp" }, { entity: "sensor.outside_humidity", name: "Humidity" }, { entity: "sensor.wind", name: "Wind" } ] },
    { type: "button", entity: null, name: "Movie night", action: { kind: "call", domain: "scene", service: "turn_on", data: null, target: { entity_id: "scene.movie" } } },
    { type: "button", entity: "lock.front_door", name: "Front door", action: { kind: "toggle" } },
    { type: "calendar", title: "Next up", entities: ["calendar.family"] },
    { type: "unsupported", card_type: "custom:mushroom-chips-card", title: null } ] },
  { title: "Garden", cards: [ { type: "tile", entity: "switch.garden_lights", name: null } ] } ] }
var states = {
  "light.living": { s: "on", n: "Living ceiling", a: { brightness: 180 } },
  "light.reading": { s: "off", n: "Reading lamp" },
  "climate.living": { s: "heat", n: "Living thermostat", a: { current_temperature: 20.6, temperature: 21, target_temp_step: 0.5, hvac_action: "heating" } },
  "light.kitchen": { s: "off", n: "Kitchen spots" },
  "switch.coffee": { s: "on", n: "Coffee" },
  "cover.kitchen": { s: "open", n: "Kitchen blinds", a: { current_position: 70 } },
  "sensor.outside_temperature": { s: "6.43", n: "Outside", u: "°C" },
  "sensor.outside_humidity": { s: "87", n: "Humidity", u: "%" },
  "sensor.wind": { s: "14.2", n: "Wind", u: "km/h" },
  "lock.front_door": { s: "locked", n: "Front door" },
  "switch.garden_lights": { s: "off", n: "Garden lights" },
  "calendar.family": { s: "off", n: "Family", a: { message: "Dentist", start_time: "2026-12-08 09:00:00" } }
}
var settings = { dashboard: "tablet", calendars: ["calendar.family"], writable: ["calendar.family"], config_path: "/home/root/.config/paperhass/config.toml", version: "0.3.1", house_config: "", house_configs: ["thuis", "dashboard"], house_config_used: "thuis",
  available: [ { id: "calendar.family", name: "Family", can_create: true }, { id: "calendar.work", name: "Work", can_create: false }, { id: "calendar.holidays_be", name: "Holidays in Belgium", can_create: false } ] }
function iso(base, dayOffset, h, m) { var d = new Date(base); d.setDate(d.getDate() + dayOffset); d.setHours(h, m, 0, 0); return d.toISOString() }
function ymd(base, off) { var d = new Date(base); d.setDate(d.getDate() + off); return d.getFullYear() + "-" + ("0"+(d.getMonth()+1)).slice(-2) + "-" + ("0"+d.getDate()).slice(-2) }
function events(start) { var b = new Date(start); return [
  { calendar: "calendar.holidays_be", summary: "Feast day", start: ymd(b,0), end: ymd(b,1), all_day: true },
  { calendar: "calendar.work", summary: "Stand-up", start: iso(b,0,9,30), end: iso(b,0,9,45), all_day: false },
  { calendar: "calendar.family", summary: "Dentist", start: iso(b,1,9,0), end: iso(b,1,9,30), all_day: false, location: "Centrum" },
  { calendar: "calendar.family", summary: "Dinner with friends", start: iso(b,2,19,0), end: iso(b,2,22,0), all_day: false },
  { calendar: "calendar.work", summary: "Deploy paperhass v0.1", start: iso(b,3,14,0), end: iso(b,3,15,0), all_day: false },
  // a busy day and a holiday over several days, for the month view
  { calendar: "calendar.family", summary: "School trip", start: ymd(b,10), end: ymd(b,11), all_day: true },
  { calendar: "calendar.work", summary: "Planning", start: iso(b,10,9,0), end: iso(b,10,10,0), all_day: false },
  { calendar: "calendar.work", summary: "Review", start: iso(b,10,11,0), end: iso(b,10,12,0), all_day: false },
  { calendar: "calendar.family", summary: "Football", start: iso(b,10,17,0), end: iso(b,10,18,30), all_day: false },
  { calendar: "calendar.family", summary: "Birthday dinner", start: iso(b,10,19,0), end: iso(b,10,22,0), all_day: false },
  { calendar: "calendar.holidays_be", summary: "Christmas holiday", start: ymd(b,22), end: ymd(b,26), all_day: true },
  { calendar: "calendar.family", summary: "Swimming lesson for the kids", start: iso(b,16,18,30), end: iso(b,16,19,30), all_day: false } ] }
