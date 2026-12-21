.pragma library
// Shared helpers. No Qt-only APIs, so this also runs in a plain JS test.

// Keep in sync with backend/src/protocol.rs
var F_HELLO = 1, F_REFRESH = 2, F_TOGGLE = 10, F_CALL = 11, F_CAL_RANGE = 20, F_CAL_CREATE = 21,
    F_GET_SETTINGS = 30, F_SAVE_SETTINGS = 31, F_ROBOT = 40, F_FEEDS = 41;
var B_STATUS = 100, B_LAYOUT = 101, B_STATES = 102, B_CAL_EVENTS = 103, B_CAL_RESULT = 104,
    B_SETTINGS = 105, B_ERROR = 106, B_HOME = 107, B_FORECAST = 108, B_AGENDA = 109;

var TAPPABLE = ["light", "switch", "fan", "input_boolean", "automation", "siren", "humidifier",
    "media_player", "cover", "scene", "script", "button", "input_button", "lock", "valve", "vacuum"];
var ON_STATES = ["on", "open", "opening", "unlocked", "playing", "home", "heat", "cool", "heat_cool", "auto", "cleaning"];

function domain(id) { return (id || "").split(".")[0]; }

function tappable(id) { return TAPPABLE.indexOf(domain(id)) >= 0; }

function isOn(st) { return !!st && ON_STATES.indexOf(st.s) >= 0; }

function unavailable(st) { return !st || st.s === "unavailable" || st.s === "unknown"; }

function name(id, override, st) {
    if (override) return override;
    if (st && st.n) return st.n;
    var p = (id || "").split(".");
    return (p[1] || p[0] || "").replace(/_/g, " ");
}

function roundNum(s) {
    var n = Number(s);
    if (s === "" || isNaN(n)) return s;
    return Math.abs(n) >= 100 ? String(Math.round(n)) : String(Math.round(n * 10) / 10);
}

var LABELS = {
    on: "On", off: "Off", open: "Open", closed: "Closed", opening: "Opening", closing: "Closing",
    locked: "Locked", unlocked: "Unlocked", unavailable: "Unavailable", unknown: "Unknown",
    home: "Home", not_home: "Away", playing: "Playing", paused: "Paused", idle: "Idle",
    heat: "Heat", cool: "Cool", auto: "Auto", heat_cool: "Heat/Cool"
};

function display(id, st) {
    if (!st) return "—";
    var d = domain(id);
    if (d === "light" && st.s === "on" && st.a && st.a.brightness !== undefined)
        return "On · " + Math.round(st.a.brightness / 2.55) + "%";
    if (d === "climate" && st.a && st.a.current_temperature !== undefined)
        return roundNum(String(st.a.current_temperature)) + " °C · " + (LABELS[st.s] || st.s);
    if (d === "cover" && st.a && st.a.current_position !== undefined && st.s === "open")
        return "Open · " + st.a.current_position + "%";
    if (d === "scene" || d === "script" || d === "button" || d === "input_button") return "Tap to run";
    if (LABELS[st.s]) return LABELS[st.s];
    var v = roundNum(st.s);
    return st.u ? v + " " + st.u : v;
}

function weather(st) {
    if (!st) return "—";
    var cond = st.s.replace(/-/g, " ");
    var t = st.a && st.a.temperature !== undefined ? roundNum(String(st.a.temperature)) + " °C · " : "";
    return t + cond.charAt(0).toUpperCase() + cond.slice(1);
}

// ---- dates (local time) ----
function pad(n) { return n < 10 ? "0" + n : "" + n; }
function startOfDay(d) { return new Date(d.getFullYear(), d.getMonth(), d.getDate()); }
function addDays(d, n) { return new Date(d.getFullYear(), d.getMonth(), d.getDate() + n, d.getHours(), d.getMinutes()); }
// weekStart: 1 = Monday (default), 0 = Sunday
function startOfWeek(d, weekStart) {
    var ws = weekStart === undefined ? 1 : weekStart;
    var s = startOfDay(d); var wd = (s.getDay() - ws + 7) % 7; return addDays(s, -wd);
}
function startOfMonth(d) { return new Date(d.getFullYear(), d.getMonth(), 1); }
function addMonths(d, n) { return new Date(d.getFullYear(), d.getMonth() + n, 1); }
// Days shown in a month grid: whole weeks from the week of the 1st to the week of the last day.
function monthGridDays(d, weekStart) {
    var first = startOfMonth(d), start = startOfWeek(first, weekStart);
    var last = new Date(d.getFullYear(), d.getMonth() + 1, 0);
    var n = Math.round((startOfDay(last) - start) / 86400000) + 1;
    return Math.ceil(n / 7) * 7;
}
function ymd(d) { return d.getFullYear() + "-" + pad(d.getMonth() + 1) + "-" + pad(d.getDate()); }
function hm(d) { return pad(d.getHours()) + ":" + pad(d.getMinutes()); }
var DAYS = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
var MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
var MONTHS_FULL = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
function monthLabel(d) { return MONTHS_FULL[d.getMonth()] + " " + d.getFullYear(); }
function weekdayShort(i) { return DAYS[i].slice(0, 3); }
function dayLabel(d) { return DAYS[d.getDay()] + " " + d.getDate() + " " + MONTHS[d.getMonth()]; }

// "2026-12-07" (all-day) is a local date; date-times carry an offset.
function parseEventDate(s) {
    if (s.length === 10) { var p = s.split("-"); return new Date(+p[0], +p[1] - 1, +p[2]); }
    return new Date(s);
}

// Group events by local day within [start, end). All-day events that span days appear on each day.
function groupByDay(events, start, days) {
    var out = [];
    for (var i = 0; i < days; i++) {
        var day = addDays(start, i), next = addDays(start, i + 1), list = [];
        for (var j = 0; j < events.length; j++) {
            var e = events[j], es = parseEventDate(e.start), ee = parseEventDate(e.end);
            if (es < next && ee > day) list.push({
                summary: e.summary, calendar: e.calendar, location: e.location || "", all_day: e.all_day,
                time: e.all_day ? "All day" : (es < day ? "…" : hm(es)) + " – " + (ee >= next ? "…" : hm(ee))
            });
        }
        list.sort(function (a, b) { return (a.all_day === b.all_day) ? a.time.localeCompare(b.time) : (a.all_day ? -1 : 1); });
        out.push({ label: dayLabel(day), date: day, events: list });
    }
    return out;
}

function timeAgo(ms, now) {
    if (!ms) return "never";
    var s = Math.max(0, Math.round((now - ms) / 1000));
    if (s < 60) return "just now";
    if (s < 3600) return Math.round(s / 60) + " min ago";
    var d = new Date(ms);
    return hm(d);
}
