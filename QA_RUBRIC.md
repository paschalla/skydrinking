# `skydrinking.cargoship.lol` — QA Verification Rubric (v3.1)

Target URL: `https://skydrinking.cargoship.lol`

- **R1 — Transport, WASM & Pages Functions:**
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
- **R4 — 4 Collapsible Drawers & Minimal Chrome:**
  - `Flight`, `Map`, `Chat`, and `vibes, bro` open exclusively and close on `Escape` or outside click.
  - Zero 9-button floating toolbar over the map; cameras, layers, and basemaps work inside `Map`.
  - All 5 vibes, live Pilot PA trigger (`🔔` + `Ding & Announce`), and Voice/Mute toggles work cleanly.
  - Collapsible bottom runway scrubber collapses/expands and scrubs cleanly.
- **R5 — Reusable Friend-Flight Toy:**
  - `/?flight=DAL42&from=LAX&to=JFK&theme=bourbon&mute=1` loads `LAX → JFK` (~2,475 mi, `FL350`, Bourbon theme, `KLAX`/`KJFK` weather cards, chat room `DAL42`).
  - Applying `SWA123` / `DEN` → `MIA` via the `Flight` drawer updates URL params, route, telemetry, and chat room live.
- **R6 — Live Workers AI Pilot PA (`/api/pa`) & Pilot Fallback:**
  - Triggering `🔔` (quick PA button) or `🔔 Ding & Announce` calls `POST /api/pa`, receives live unscripted pilot speech (`engineStats.lastPaSource === 'workers-ai'`), displays it in `#paToastBanner` and `#paTickerText`, and respects `mute=1`.
  - Intercepting `/api/pa` with `503` exercises the pilot-style fallback brief (`engineStats.lastPaSource === 'fallback'`, non-empty telemetry-grounded fallback text, and pilot difficulty toast visible).
- **R7 — Dead-Simple No-Credential Cabin Shoutbox (`/api/chat`):**
  - Open `Chat` drawer on a dedicated QA room (e.g. `?flight=QATEST9&from=PHX&to=IAD&mute=1`), set nickname, post a message including an XSS payload (`<b>hi</b> <img src=x onerror=window.__XSS=1>`), verify message appears escaped as literal text (`window.__XSS === undefined`), persists across page reload, and shows nickname chip saved in `localStorage`.
  - Foreign `Origin` rejected (`403`) on `POST /api/chat` and `POST /api/pa`.
- **R8 — Visual Inspection:**
  - Screenshots (`desktop-v31-hero.png`, `desktop-v31-compact-chat.png`, `desktop-v31-200pct.png`, `mobile-v31-hero.png`, `mobile-v31-chat.png`) inspected via `read_file` for crisp hierarchy, unclipped descenders, and calm dark surfaces.
