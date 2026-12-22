# PaperHass

Home Assistant on the reMarkable. A native [AppLoad](https://github.com/asivery/rm-appload) app, in landscape,
with two designs:

- **Dashboard design** (v0.2+): greeting, status, a "You are in" room card from your room tracker, quick buttons, the
  vacuum robot, weather and agenda, and the pages Rooms, Climate, Energy and Security, in English or Dutch. Its house
  config comes from the [**PaperHass Dashboard**](https://github.com/cyrilknops/paperhass-dashboard) integration in
  Home Assistant (see below).
- **Classic** (v0.1): any Lovelace dashboard as e-ink tiles. Used when Home Assistant has no house config.

![Dashboard design, home screen](docs/screenshots/design.png)

| Kamers | Klimaat | Veiligheid |
|---|---|---|
| ![kamers](docs/screenshots/kamers.png) | ![klimaat](docs/screenshots/klimaat.png) | ![veiligheid](docs/screenshots/veiligheid.png) |

*Screenshots use sample data (rendered with the desktop mock in `dev/`).*

## Set up the Dashboard design

Use [**PaperHass Dashboard**](https://github.com/cyrilknops/paperhass-dashboard): a small public integration (HACS) that
makes the house config from a setup form, so you need no YAML:

1. Install **PaperHass Dashboard** with HACS (custom repository `https://github.com/cyrilknops/paperhass-dashboard`,
   type *Integration*) and restart Home Assistant.
2. *Settings → Devices & services → Add integration → PaperHass Dashboard*: pick **English** or **Dutch** and your
   weather entity.
3. *Configure* for the rest: calendars, energy sensors, doors and garage, heating zones, robot vacuum and quick buttons
   (scripts and scenes). Everything is optional: a part you leave empty is not shown.
4. Install PaperHass **v0.3.2 or later** on the tablet (below). It downloads the house config with its token.

Rooms and floors come from your Home Assistant areas and floors. "You are in" shows your room when your person has a
room tracker, for example [Room Presence](https://github.com/cyrilknops/room-presence).

![Dashboard design in English](docs/screenshots/design-en.png)

*Sample data, rendered with the desktop mock (`python3 dev/render.py shots --lang=en`).*

## Dashboard design: one source of truth

The integration serves the house config (labels, quick buttons, status entities, vacuum robot …) as JavaScript
constants at `/paperhass_dashboard/house.js`. The backend downloads that file from your Home Assistant, cuts out the
"house config" block and runs it in [boa](https://boajs.dev) (a JavaScript engine in Rust, with no network, DOM or
file access, and with loop and recursion limits). It then builds the rooms, labels and counts: devices per room, relay
and power lights, "lights on", and your room from the room tracker of the person that is linked to the token's user.
Change the integration's options, tap ↻ on the tablet, and the tablet follows. A copy is cached on the tablet
(`house.json`) for an offline start.

## What it does

- **Dashboard** – reads a Lovelace dashboard (`lovelace/config`) and draws the cards it knows as native QML tiles.
  Unknown cards show as "not supported", so the layout keeps its shape.
- **Control** – tap a tile to toggle it. Hold a light for brightness steps. Thermostat with − / +. Buttons run their
  `tap_action` (toggle or `perform-action`).
- **Calendar** – day, week and month agenda from HA `calendar.*` entities (the week starts on Monday or Sunday, in Settings). Add events (timed or all-day) to the calendars
  that you allow.
- **E-ink first** – black, white and two greys, no animations, big touch targets, page buttons instead of smooth
  scrolling, and state updates grouped to at most one screen update every 2 s.
- **Sleep aware** – the backend sees that the tablet woke up and reconnects at once.

Supported cards: `tile`, `entities`, `glance`, `button`, `light`, `sensor`, `entity`, `gauge`, `thermostat`,
`humidifier`, `weather-forecast`, `calendar`, `heading`, `markdown` (no templates), `vertical-stack`,
`horizontal-stack`, `grid`, `conditional` (inner card always shown), `panel` and `sections` views.

## How it works

```
reMarkable (xochitl + XOVI + AppLoad)                         Home Assistant
┌──────────────────┐  JSON messages  ┌──────────────────────┐  wss + token  ┌──────────────┐
│ QML frontend     │ ◀────────────▶ │ Rust backend         │ ◀───────────▶ │ WebSocket API│
│ app/ui/*.qml     │  AppLoad socket │ backend/ (static bin)│               │              │
└──────────────────┘                 └──────────────────────┘               └──────────────┘
```

- The **backend** (`backend/`) is a static Rust binary (rustls, no system libraries). AppLoad starts it when you open
  the app and stops it when you close the app. It holds the token and the only network connection.
- The **frontend** (`app/ui/`) is plain QtQuick 2 QML. It never talks to the network.
- Message types are in `backend/src/protocol.rs` and `app/ui/Util.js`.
- The backend can only call services in an allow-list (lights, switches, covers, climate, scenes, …). It refuses
  e.g. `homeassistant.restart`, even if the QML asks for it.

The full spec with diagrams is in [`docs/spec.html`](docs/spec.html).

## Install

### 1. Requirements

- A reMarkable 1, 2, Paper Pro or Paper Pro Move in **developer mode**, firmware **3.22 or later**.
- **XOVI + AppLoad** on the tablet. The easy way is [Vellum](https://remarkable.guide/guide/software/vellum.html):
  install Vellum, then add the `xovi` package and the AppLoad package (see the
  [xovi guide](https://remarkable.guide/guide/software/xovi.html) and the package index at
  [vellum.delivery](https://vellum.delivery)). The manual steps are at
  [xovi.bearblog.dev/appload](https://xovi.bearblog.dev/appload) (rM1/rM2 use `appload_arch=arm32`).
  After a firmware update you may need to run XOVI's rebuild step again.
- SSH access to the tablet (USB: `ssh root@10.11.99.1`; the password is in *Settings → Help → Copyrights and licenses*).
  An SSH key is better: `ssh-copy-id root@10.11.99.1`.

### 2. Home Assistant

1. Make a **user for the tablet** (Settings → People → Users), for example `tablet`. Log in as it once and make a
   **long-lived access token** (profile → Security). You can revoke this token at any time without effect on other
   devices.
2. Make a **dashboard for the tablet** with URL `dashboard-tablet` (Home Assistant needs a `-` in a dashboard URL). [`ha/tablet-dashboard.yaml`](ha/tablet-dashboard.yaml) is an
   example that you can paste in the raw configuration editor.

### 3. Tablet

Download `paperhass-<version>-rm2.zip` (rM1/rM2) or `-rmpp.zip` (Paper Pro / Move) from
[Releases](https://github.com/cyrilknops/paperhass/releases), or build it (see below). Then:

```sh
./scripts/install.sh 10.11.99.1 paperhass-0.3.2-rm2.zip
```

The script copies the app and asks for the HA URL, the dashboard and the token. It writes the config on the tablet
with mode 600. On the tablet: AppLoad menu → *Reload* → **Home Assistant**.

## Configuration

`/home/root/.config/paperhass/config.toml`:

```toml
url        = "https://ha.example.com"   # external or LAN URL; https:// or http://
token      = "<long-lived access token>"
dashboard  = "dashboard-tablet"         # Lovelace url_path; empty = default dashboard
calendars  = ["calendar.family"]        # shown in the agenda; empty = all calendars
writable   = ["calendar.family"]        # "+ Event" may add to these
throttle_ms = 2000                      # min. time between two screen updates
week_start = 1                          # month view: 1 = Monday, 0 = Sunday
house_config = ""                       # Dashboard design: "" = auto, "panel" or "dashboard"
panel_path = ""                         # optional: URL path of your own panel file with a house config block
```

`dashboard`, `calendars` and `writable` can also be changed on the tablet (Settings page).

Advanced: `panel_path` points to your own panel file in Home Assistant that has the same "house config" block. When
Home Assistant serves both, **Settings → House config** lets you choose.

## Development

```sh
cd backend && cargo test                 # unit tests + end-to-end test with a fake HA server
python3 dev/render.py shots              # render the QML offscreen with a mock AppLoad (needs PySide6)
python3 dev/render.py shots --lang=en    # the same with the English sample (PaperHass Dashboard config)
./scripts/build.sh rm2                   # package for rM1/rM2 (needs cargo-zigbuild and Qt rcc)
```

`dev/mock/` contains a stand-in for the `net.asivery.AppLoad` QML module with sample data. You can also use the
AppLoad PC emulator: `./scripts/build.sh pc`.

## Status and known limits

- v0.3.2: the house config comes from PaperHass Dashboard; a custom panel file is optional (`panel_path`).
- v0.3: the Dashboard design in English or Dutch (`LANG` in the house config), only the tiles that are set up, doors from
  `E.doors`, and the house config is downloaded with the HA token (needed by PaperHass Dashboard).
- v0.1 runs on a reMarkable 2 with firmware 3.29 (Qt 6.10). v0.2 is tested with unit tests, end-to-end tests
  against a fake HA (also for the Dashboard mode) and the desktop render, turned as on the tablet.
- PaperHass has its own on-screen keyboard (QWERTY/AZERTY), and a Type Folio works too. In Settings → Keyboard you can pick the reMarkable keyboard instead; it is only used in portrait, because the reMarkable always draws it in portrait. With the reMarkable keyboard, use **Close keyboard** at the top of the screen to close it.
- Conditional cards always show their inner card. Templates in markdown cards are not rendered.

## Icons

Material Design Icons 7.4.47 (`app/fonts/mdi.ttf`, Pictogrammers Free License: icons Apache 2.0, font OFL), the same
`mdi:` names as Home Assistant.

## License

GPL-3.0-or-later. The AppLoad socket protocol follows [asivery/rm-appload](https://github.com/asivery/rm-appload) (GPL-3.0).
