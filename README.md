# get in nerd, we're skydrinking.

Live **Rust/WebAssembly** flight radar toy deployed at **[https://skydrinking.cargoship.lol](https://skydrinking.cargoship.lol)** — defaults to **UAL1017** (`PHX → IAD`), and works for **any friend's flight** via URL query parameters or the **Flight** drawer.

## Shareable Friend-Flight URLs

```text
https://skydrinking.cargoship.lol/?flight=DAL42&from=LAX&to=JFK
https://skydrinking.cargoship.lol/?flight=SWA123&from=DEN&to=MIA&theme=bourbon
```

Supported params: `flight`, `from`, `to`, `dep`, `arr`, `dgate`, `agate`, `aircraft`, `theme` (`skydrink`, `radar`, `bourbon`, `phosphor`, `violet`), `mute=1`.

## Architecture (v3)

- **`src/airports.rs`** — 115+ US & international airport catalog with IATA/ICAO lookup & search.
- **`src/geo.rs`** — Spherical great-circle (`slerp`) routing, haversine/bearing math, dynamic vertical profile & SVG path builder.
- **`src/engine.rs`** — Dynamic trip resolver, flight frame telemetry engine, NWS decoder, `adsb.lol` (incl. tail `reg`/`acType`) & OpenSky parsers, and PA announcement generator.
- **`functions/api/adsb/[[path]].js`** — Cloudflare Pages Function allowlisted proxy for live CORS-free `api.adsb.lol` tracking.
- **`web/`** — Calm dark-HUD shell with full-width dynamic `Unbounded` 900 masthead, 3 collapsible drawers (`Flight`, `Map`, `vibes, bro`), collapsible board/scrubber, and PA chime + Web Speech TTS.

## Local Build & Deploy

```bash
./scripts/build.sh              # cargo test + wasm32 release -> dist/
./scripts/deploy-cloudflare.sh  # deploys dist/ + functions/ to Cloudflare Pages
```
