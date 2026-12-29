# get in nerd, we're skydrinking.

Live **Rust/WebAssembly** flight radar toy deployed at **[https://skydrinking.cargoship.lol](https://skydrinking.cargoship.lol)** — defaults to **UAL1017** (`PHX → IAD`), and works for **any friend's flight** via URL query parameters or the **Flight** drawer.

## Shareable Friend-Flight URLs

```text
https://skydrinking.cargoship.lol/?flight=DAL42&from=LAX&to=JFK
https://skydrinking.cargoship.lol/?flight=SWA123&from=DEN&to=MIA&theme=bourbon
```

Supported params: `flight`, `from`, `to`, `dep`, `arr`, `dgate`, `agate`, `aircraft`, `theme` (`skydrink`, `radar`, `bourbon`, `phosphor`, `violet`), `mute=1`.

## Architecture (v3.1)

- **`src/airports.rs`** — 115+ US & international airport catalog with IATA/ICAO lookup & search.
- **`src/geo.rs`** — Spherical great-circle (`slerp`) routing, haversine/bearing math, dynamic vertical profile & SVG path builder.
- **`src/engine.rs`** — Dynamic trip resolver, flight frame telemetry engine, NWS decoder, `adsb.lol` (incl. tail `reg`/`acType`) & OpenSky parsers.
- **`functions/api/adsb/[[path]].js`** — Cloudflare Pages Function allowlisted proxy for live CORS-free `api.adsb.lol` tracking.
- **`functions/api/pa.js`** — Cloudflare Workers AI (`@cf/meta/llama-3.2-3b-instruct` with `@cf/meta/llama-3.1-8b-instruct-fast` fallback) live on-the-fly Pilot PA generator grounded in live telemetry + destination weather + upcoming window sights, paired with Web Audio 3-tone airport chime and Web Speech API TTS.
- **`functions/api/chat.js` + `server/shoutbox.py`** — Dead-simple no-credential per-flight Cabin Shoutbox (pick a nickname, chat away), proxied via Cloudflare Pages `/api/chat` to a tiny zero-dependency Python 3 + SQLite WAL service (`skydrinking-chat.service` on `aw:47196` via `cloudflared-proj`).
- **`web/`** — Calm dark-HUD shell with full-width dynamic `Unbounded` 900 masthead, 4 collapsible drawers (`Flight`, `Map`, `Chat`, `vibes, bro`), quick `🔔 PA` trigger, and collapsible board/scrubber.

## Local Build & Deploy

```bash
./scripts/build.sh              # cargo test + wasm32 release -> dist/
./scripts/deploy-cloudflare.sh  # deploys dist/ + functions/ to Cloudflare Pages
```
