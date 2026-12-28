# `skydrinking.cargoship.lol` — QA Verification Rubric (v2 Rust/WASM)

Target URL: `https://skydrinking.cargoship.lol`

- **R1 — Deployment & Transport:**
  - `GET /` returns `HTTP/2 200` (`text/html`).
  - `GET /skydrinking_core.wasm` returns `HTTP/2 200` with `content-type: application/wasm`.
  - Security headers present: `x-content-type-options: nosniff`, `x-frame-options: DENY`, `strict-transport-security`.
- **R2 — Rust/WASM Core Active & Error-Free:**
  - `window.__SKYDRINKING_ENGINE__.ready === true`.
  - `backend === 'rust-wasm'`, `totalFrames >= 1`, `wasmBytes > 10000`.
  - `#wasmStatusBadge` visible in header and `#valWasmEngine` shows `skydrinking-core`.
  - Zero uncaught `pageerror` exceptions and zero console errors originating from app scripts/WASM.
- **R3 — Map & Vector Geometry:**
  - Leaflet `#map` container renders with non-zero width and height.
  - SVG/Canvas vector overlays present, plane marker + PHX/IAD markers + 10 landmark pins rendered.
  - Layer toggles (`NEXRAD`, `Fixes`, `Landmarks`, `Traffic`) toggle cleanly.
  - Base map button cycles `ATC Vector` → `Dark OSM` → `Satellite` → `Esri Dark` → `ATC Vector`.
- **R4 — Flight Telemetry, Scrubber & 60× Preview:**
  - Scrubbing `#flightScrubber` to `0`, `500`, `1000` updates `#valAlt` (`1,135 ft` → `29,000 ft` → `313 ft`), `#valDistRem`, `#valDistFlown`, `#drinkStatusBadge`, `#nextLandmarkTitle`, and SVG `#profPlaneDot` (`cx`/`cy`).
  - Clicking `Preview 60×` advances the scrubber; clicking `Live Clock` snaps back to real-time mode.
- **R5 — Header Controls, Themes, Leg/Flight Search & PA:**
  - Clicking all 5 theme swatches updates CSS `--accent`.
  - Clicking `ARR: UAL709` shows `#inboundBanner` and sets `#headerFlightTitle` to `UAL709`.
  - Submitting custom callsign `DAL42` updates `#headerFlightTitle` and external links.
  - Clicking `DEP: UAL1017` restores outbound state and hides `#inboundBanner`.
  - Clicking `PA Chime` (with `--mute-audio`) cycles `#paTickerText` and shows toast.
- **R6 — Sidebar Tabs, Weather & Modals:**
  - Switching `Flight Board`, `Terminals & WX`, and `Lounge & Sights` toggles tab panels cleanly.
  - `Terminals & WX` shows KPHX/KIAD cards and 8 ambient traffic items.
  - `Lounge & Sights` lists 10 landmarks and 6 timeline milestones.
  - `ATC Feed` modal opens, accepts callsign edit, and closes cleanly.
- **R7 — Responsive Layout & Visual Sanity:**
  - Desktop (`1440x900`) and Mobile (`390x844`) viewports have zero horizontal overflow (`scrollWidth <= clientWidth + 2`).
  - Screenshots captured and visually inspected for clean layout, legible typography, and no overlapping broken elements.
