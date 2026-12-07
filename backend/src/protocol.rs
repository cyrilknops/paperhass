//! Message types between the QML frontend and the backend.
//! Payloads are JSON. Keep this file in sync with `app/ui/Protocol.js`.

// Frontend -> backend
pub const F_HELLO: u32 = 1; // frontend is ready; backend sends status, layout, states
pub const F_REFRESH: u32 = 2; // reload dashboard and states (also forces reconnect)
pub const F_TOGGLE: u32 = 10; // {"entity_id": "..."}
pub const F_CALL: u32 = 11; // {"domain","service","data"?,"target"?}
pub const F_CAL_RANGE: u32 = 20; // {"start": iso, "end": iso}
pub const F_CAL_CREATE: u32 = 21; // {"calendar","summary","start","end","all_day","description"?}
pub const F_GET_SETTINGS: u32 = 30;
pub const F_SAVE_SETTINGS: u32 = 31; // {"dashboard","calendars":[],"writable":[]}

// Backend -> frontend
pub const B_STATUS: u32 = 100; // {"state","message","last_update"}
pub const B_LAYOUT: u32 = 101; // {"title","views":[...]}
pub const B_STATES: u32 = 102; // {"<entity_id>": {s,n,u,a}}
pub const B_CAL_EVENTS: u32 = 103; // {"start","end","events":[...]}
pub const B_CAL_RESULT: u32 = 104; // {"ok":bool,"error"?}
pub const B_SETTINGS: u32 = 105; // {"dashboard","calendars","writable","available":[{id,name,can_create}]}
pub const B_ERROR: u32 = 106; // {"message"}
