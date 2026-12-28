# get in nerd, we're skydrinking.

Live **UAL1017** (PHX → IAD) flight radar console, deployed at **[https://skydrinking.cargoship.lol](https://skydrinking.cargoship.lol)** and powered by a **Rust/WebAssembly** core (`skydrinking-core`) for the gag and zero-GC telemetry math.

## Architecture

- **`src/data.rs`** — US vector coastline/water/state geometry, airports, schedule, filed route waypoints, 10 window-seat landmarks, 5 themes, ambient traffic, and PA announcements.
- **`src/geo.rs`** — Haversine distance, forward bearing, piecewise corridor interpolation, vertical flight profile (FL290), and SVG path generation.
- **`src/engine.rs`** — Flight frame computation, NWS surface weather decoder (`VFR`/`MVFR`/`IFR`/`LIFR`), `adsb.lol` & OpenSky parsers, ambient traffic orbital stepper, and callsign sanitization.
- **`src/lib.rs`** — Safe `thread_local!` UTF-8 JSON WASM ABI exports + unit tests.
- **`web/`** — Thin HTML/CSS/Leaflet UI shell (`index.html`, `app.js`, `_headers`) that hydrates geometry and runs every telemetry tick inside `skydrinking_core.wasm`.
- **`legacy/v1-original.html`** — Verbatim original single-file HTML deployed immediately as v1.

## Local Build & Deploy

```bash
./scripts/build.sh              # runs cargo test + wasm32 release build -> dist/
./scripts/deploy-cloudflare.sh  # deploys dist/ to Cloudflare Pages (skydrinking.cargoship.lol)
```

## QA

See [QA_RUBRIC.md](./QA_RUBRIC.md) for the R1–R7 end-to-end verification checklist.
