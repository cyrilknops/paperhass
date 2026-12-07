# PaperHass

Home Assistant on the reMarkable. A native [AppLoad](https://github.com/asivery/rm-appload) app that shows your
Lovelace dashboard as e-ink tiles, lets you control entities, and shows and adds calendar events.

| Dashboard | Week agenda | New event |
|---|---|---|
| ![dashboard](docs/screenshots/dashboard.png) | ![week](docs/screenshots/week.png) | ![event](docs/screenshots/event.png) |

*Screenshots use sample data (rendered with the desktop mock in `dev/`).*

## What it does

- **Dashboard** – reads a Lovelace dashboard (`lovelace/config`) and draws the cards it knows as native QML tiles.
  Unknown cards show as "not supported", so the layout keeps its shape.
- **Control** – tap a tile to toggle it. Hold a light for brightness steps. Thermostat with − / +. Buttons run their
  `tap_action` (toggle or `perform-action`).
- **Calendar** – day and week agenda from HA `calendar.*` entities. Add events (timed or all-day) to the calendars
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
./scripts/install.sh 10.11.99.1 paperhass-0.1.0-rm2.zip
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
```

`dashboard`, `calendars` and `writable` can also be changed on the tablet (Settings page).

## Development

```sh
cd backend && cargo test                 # unit tests + end-to-end test with a fake HA server
python3 dev/render.py shots              # render the QML offscreen with a mock AppLoad (needs PySide6)
./scripts/build.sh rm2                   # package for rM1/rM2 (needs cargo-zigbuild and Qt rcc)
```

`dev/mock/` contains a stand-in for the `net.asivery.AppLoad` QML module with sample data. You can also use the
AppLoad PC emulator: `./scripts/build.sh pc`.

## Status and known limits

- Version 0.1 is tested with the unit tests, the end-to-end test against a fake HA server and the desktop render.
  It is **not yet tested on a real tablet**. The first device test checks: the Qt version in firmware 3.29,
  the on-screen keyboard and the screen refresh.
- PaperHass has its own on-screen keyboard (QWERTY/AZERTY). If the reMarkable keyboard also opens, turn one off in Settings.
- Conditional cards always show their inner card. Templates in markdown cards are not rendered.

## License

GPL-3.0-or-later. The AppLoad socket protocol follows [asivery/rm-appload](https://github.com/asivery/rm-appload) (GPL-3.0).
