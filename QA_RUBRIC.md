# `skydrinking.cargoship.lol` — QA Verification Rubric (v3)

Target URL: `https://skydrinking.cargoship.lol`

- **R1 — Transport, WASM & Pages Proxy:**
  - `GET /` → `HTTP/2 200` (`text/html`).
  - `GET /skydrinking_core.wasm` → `HTTP/2 200` (`content-type: application/wasm`).
  - `GET /api/adsb/v2/callsign/UAL1017` → `HTTP/2 200` JSON with `x-skydrinking-proxy: pages-fn`.
  - `GET /api/adsb/etc/passwd` → `403` (allowlist enforced).
  - Security headers (`x-content-type-options: nosniff`, `x-frame-options: DENY`, `strict-transport-security`) present.
- **R2 — Rust/WASM v3.0.0 & Zero App/CORS Errors:**
  - `window.__SKYDRINKING_ENGINE__.ready === true`, `version === '3.0.0'`, `bootstrapCounts.airports >= 100`.
  - `0` page errors, `0` CORS errors, `0` app/WASM console errors.
- **R3 — Full-Width Dynamic Masthead & Responsive Fit:**
  - Desktop (`1440x900`): `#heroMasthead[data-compact="false"]`, `h1` `Unbounded` `900` `lowercase`, wide single line; hovering `#map` shrinks to `data-compact="true"`; clicking masthead expands back.
  - Zoom-200% equivalent (`960x540`): readable, zero clutter, `0px` horizontal overflow.
  - Mobile (`390x844`): 2-line masthead on load, tapping `#map` shrinks masthead, mobile bottom sheet toggles cleanly, `0px` horizontal overflow.
- **R4 — 3 Collapsible Drawers & Minimal Chrome:**
  - `Flight`, `Map`, and `vibes, bro` open exclusively and close on `Escape` or outside click.
  - Zero 9-button floating toolbar over the map; cameras, layers, and basemaps work inside `Map`.
  - All 5 vibes, `Ding & Announce`, and `PA Voice (TTS)` toggle work inside `vibes, bro`.
  - Collapsible bottom runway scrubber collapses/expands and scrubs cleanly.
- **R5 — Reusable Friend-Flight Toy:**
  - `/?flight=DAL42&from=LAX&to=JFK&theme=bourbon&mute=1` loads `LAX → JFK` (~2,475 mi, `FL350`, Bourbon theme, `KLAX`/`KJFK` weather cards).
  - Applying `SWA123` / `DEN` → `MIA` via the `Flight` drawer updates URL params, route, and telemetry live.
- **R6 — Visual Inspection:**
  - Screenshots (`desktop-v3-hero.png`, `desktop-v3-compact.png`, `desktop-v3-200pct.png`, `mobile-v3-hero.png`, `mobile-v3-drawer.png`) inspected via `read_file` for crisp hierarchy, unclipped descenders, and calm dark surfaces.
