/**
 * skydrinking.cargoship.lol — Thin JS/Leaflet Shell over Rust/WASM (`skydrinking-core`)
 * All geodesic math, route interpolation, vertical profile SVG generation, schedule/telemetry
 * frames, NWS weather decoding, ADS-B parsing, ambient traffic drift, and callsign sanitization
 * execute inside `skydrinking_core.wasm`.
 */

(function () {
  'use strict';

  const encoder = new TextEncoder();
  const decoder = new TextDecoder();

  let wasmExports = null;
  let BOOT = null;
  let THEMES = {};
  let AIRPORTS = {};
  let ROUTE_WAYPOINTS = [];
  let ROUTE_LANDMARKS = [];
  let PA_ANNOUNCEMENTS = [];

  const engineStats = {
    ready: false,
    backend: 'rust-wasm',
    version: '0.0.0',
    wasmBytes: 0,
    lastFrameMs: 0,
    totalFrames: 0,
    bootstrapCounts: {}
  };
  window.__SKYDRINKING_ENGINE__ = engineStats;

  function readResultJson() {
    const ptr = wasmExports.wasm_result_ptr();
    const len = wasmExports.wasm_result_len();
    const view = new Uint8Array(wasmExports.memory.buffer, ptr, len);
    return JSON.parse(decoder.decode(view));
  }

  function withUtf8(str, fn) {
    const bytes = encoder.encode(str);
    const ptr = wasmExports.wasm_alloc(bytes.length || 1);
    try {
      if (bytes.length > 0) {
        new Uint8Array(wasmExports.memory.buffer, ptr, bytes.length).set(bytes);
      }
      return fn(ptr, bytes.length);
    } finally {
      wasmExports.wasm_dealloc(ptr, bytes.length || 1);
    }
  }

  function wasmBootstrap() {
    wasmExports.wasm_bootstrap_json();
    return readResultJson();
  }

  function wasmComputeFrame(req) {
    const t0 = performance.now();
    const frame = withUtf8(JSON.stringify(req), (ptr, len) => {
      wasmExports.wasm_compute_frame(ptr, len);
      return readResultJson();
    });
    engineStats.lastFrameMs = Number((performance.now() - t0).toFixed(3));
    engineStats.totalFrames += 1;
    return frame;
  }

  function wasmDecodeNws(rawText) {
    return withUtf8(rawText, (ptr, len) => {
      wasmExports.wasm_decode_nws(ptr, len);
      return readResultJson();
    });
  }

  function wasmParseAdsbLol(rawText, fallbackHdg) {
    return withUtf8(rawText, (ptr, len) => {
      wasmExports.wasm_parse_adsb_lol(ptr, len, fallbackHdg);
      return readResultJson();
    });
  }

  function wasmParseOpensky(rawText, callsign, fallbackHdg) {
    return withUtf8(rawText, (jsonPtr, jsonLen) =>
      withUtf8(callsign, (csPtr, csLen) => {
        wasmExports.wasm_parse_opensky(jsonPtr, jsonLen, csPtr, csLen, fallbackHdg);
        return readResultJson();
      })
    );
  }

  function wasmStepAmbientTraffic(phase) {
    wasmExports.wasm_step_ambient_traffic(phase);
    return readResultJson();
  }

  function wasmSanitizeCallsign(raw) {
    return withUtf8(raw, (ptr, len) => {
      wasmExports.wasm_sanitize_callsign(ptr, len);
      return readResultJson();
    });
  }

  async function loadWasmCore() {
    const url = './skydrinking_core.wasm?v=2';
    const resp = await fetch(url);
    if (!resp.ok) throw new Error(`Failed to fetch WASM (${resp.status})`);
    const bytes = await resp.arrayBuffer();
    engineStats.wasmBytes = bytes.byteLength;
    const { instance } = await WebAssembly.instantiate(bytes, {});
    wasmExports = instance.exports;
  }

  // Application UI state
  const state = {
    themeKey: 'skydrink',
    leg: 'outbound',
    callsign: 'UAL1017',
    proxyUrl: '',
    useOpenSky: true,
    followPlane: false,
    radarVisible: true,
    waypointsVisible: true,
    landmarksVisible: true,
    trafficVisible: true,
    mapStyleIdx: 0,
    isScrubbing: false,
    isPlayingSim: false,
    scrubFraction: 0,
    planeLatLng: [33.4343, -112.0116],
    planeHeading: 72,
    planeTrail: [],
    liveAdsbData: null,
    liveSource: '',
    simTrafficPhase: 0,
    currentNextLandmark: null
  };

  const BASE_MAPS = [
    { id: 'vector', name: 'ATC Vector', url: null, attr: 'Built-In ATC Vector Chart (Rust/WASM)' },
    { id: 'osm-dark', name: 'Dark OSM', url: 'https://tile.openstreetmap.org/{z}/{x}/{y}.png', attr: '&copy; OpenStreetMap contributors', className: 'dark-osm-tiles' },
    { id: 'satellite', name: 'Satellite', url: 'https://server.arcgisonline.com/ArcGIS/rest/services/World_Imagery/MapServer/tile/{z}/{y}/{x}', attr: 'Tiles &copy; Esri' },
    { id: 'esri-dark', name: 'Esri Dark', url: 'https://server.arcgisonline.com/ArcGIS/rest/services/Canvas/World_Dark_Gray_Base/MapServer/tile/{z}/{y}/{x}', attr: 'Tiles &copy; Esri' }
  ];

  let map, baseTileLayer, vectorBaseGroup, vectorCoastPoly, nexradLayer;
  let routePlannedLine, routeFlownLine, waypointGroup, landmarkGroup, trafficGroup, planeMarker;
  let lastShareText = '';
  let paIdx = 0;
  let simTimer = null;
  let toastTimeout = null;

  function buildVectorBasemap() {
    vectorBaseGroup = L.layerGroup();
    const theme = THEMES[state.themeKey];

    for (let lat = 25; lat <= 50; lat += 5) {
      L.polyline([[lat, -130], [lat, -65]], {
        color: '#1e2d4a', weight: 0.7, dashArray: '3 6', opacity: 0.45, interactive: false
      }).addTo(vectorBaseGroup);
    }
    for (let lon = -125; lon <= -65; lon += 5) {
      L.polyline([[22, lon], [52, lon]], {
        color: '#1e2d4a', weight: 0.7, dashArray: '3 6', opacity: 0.45, interactive: false
      }).addTo(vectorBaseGroup);
    }

    vectorCoastPoly = L.polygon(BOOT.usCoastlinePoly, {
      color: theme.accent,
      weight: 1.5,
      opacity: 0.55,
      fillColor: '#0e192d',
      fillOpacity: 0.92,
      interactive: false
    }).addTo(vectorBaseGroup);

    BOOT.usWaterPolys.forEach((coords) => {
      L.polygon(coords, {
        color: '#263a5e', weight: 1, fillColor: '#070d18', fillOpacity: 0.95, interactive: false
      }).addTo(vectorBaseGroup);
    });

    L.polyline(BOOT.usStateBorders, {
      color: '#273c61', weight: 1, opacity: 0.75, interactive: false
    }).addTo(vectorBaseGroup);

    BOOT.usStateLabels.forEach((lbl) => {
      L.marker([lbl.lat, lbl.lon], {
        interactive: false,
        icon: L.divIcon({
          className: 'atc-state-label',
          html: lbl.code,
          iconSize: [20, 12],
          iconAnchor: [10, 6]
        })
      }).addTo(vectorBaseGroup);
    });

    BOOT.usAviationHubs.forEach((hub) => {
      L.circleMarker([hub.lat, hub.lon], {
        radius: 2, color: '#475569', fillColor: '#64748b', fillOpacity: 0.8, weight: 1, interactive: false
      }).addTo(vectorBaseGroup);

      L.marker([hub.lat, hub.lon], {
        interactive: false,
        icon: L.divIcon({
          className: 'atc-hub-label',
          html: `<span style="margin-left:5px;">${hub.code}</span>`,
          iconSize: [28, 10],
          iconAnchor: [0, 5]
        })
      }).addTo(vectorBaseGroup);
    });

    return vectorBaseGroup;
  }

  function addAirportMarker(ap, color) {
    L.circle([ap.lat, ap.lon], {
      radius: 55560,
      color,
      weight: 1,
      dashArray: '4 6',
      fillColor: color,
      fillOpacity: 0.04,
      interactive: false
    }).addTo(map);

    const icon = L.divIcon({
      className: '',
      html: `
        <div class="flex items-center gap-1 -translate-x-1/2 -translate-y-1/2">
          <div class="w-3.5 h-3.5 rounded-full border-2 border-white shadow-lg" style="background:${color}; box-shadow: 0 0 12px ${color};"></div>
          <span class="px-1.5 py-0.5 rounded bg-[#0c1322]/90 border border-slate-700 font-mono text-[10px] font-bold text-white shadow">${ap.iata}</span>
        </div>
      `,
      iconSize: [0, 0]
    });

    L.marker([ap.lat, ap.lon], { icon })
      .bindPopup(`
        <div class="text-xs space-y-1 min-w-[170px]">
          <div class="font-mono font-bold text-sm" style="color:${color}">${ap.icao} (${ap.iata})</div>
          <div class="text-slate-300 font-medium">${ap.name}</div>
          <div class="text-slate-400 font-mono text-[11px]">${ap.gate}</div>
          <div class="text-slate-500 font-mono text-[10px]">Elev: ${ap.elevFt.toLocaleString()} ft</div>
        </div>
      `)
      .addTo(map);
  }

  function createPlaneIcon(headingDeg, labelText, mode) {
    const theme = THEMES[state.themeKey];
    const color = mode === 'live' ? '#10b981' : (mode === 'inbound' ? '#f59e0b' : theme.accent);
    const pulseClass = mode === 'live' ? 'live' : (mode === 'inbound' ? 'inbound' : '');
    return L.divIcon({
      className: '',
      html: `
        <div class="relative flex items-center justify-center" style="width:36px; height:36px;">
          <div class="plane-pulse ${pulseClass}"></div>
          <div style="transform: rotate(${headingDeg}deg); transition: transform 0.6s ease; filter: drop-shadow(0 0 8px ${color});">
            <svg width="28" height="28" viewBox="0 0 24 24" fill="${color}" stroke="#060a12" stroke-width="0.7">
              <path d="M12 2c.7 0 1.3.7 1.4 1.6l.3 5.2 7.3 4.2v2l-7.3-2.2-.2 4.7 2.5 1.8V21l-4-1.2L8 21v-1.7l2.5-1.8-.2-4.7L3 15v-2l7.3-4.2.3-5.2C10.7 2.7 11.3 2 12 2z"/>
            </svg>
          </div>
          <div class="absolute left-9 top-1/2 -translate-y-1/2 whitespace-nowrap px-2 py-0.5 rounded-md bg-[#0c1322]/92 border text-[10px] font-mono font-bold text-white shadow-lg pointer-events-none"
               style="border-color: ${color}88;">
            ${labelText}
          </div>
        </div>
      `,
      iconSize: [36, 36],
      iconAnchor: [18, 18]
    });
  }

  function initMap() {
    map = L.map('map', {
      zoomControl: true,
      preferCanvas: true,
      worldCopyJump: true
    }).setView([36.3, -95.2], 5);

    buildVectorBasemap().addTo(map);
    baseTileLayer = null;

    nexradLayer = L.tileLayer('https://mesonet.agron.iastate.edu/cache/tile.py/1.0.0/nexrad-n0q-900913/{z}/{x}/{y}.png', {
      opacity: 0.42,
      attribution: 'Built-In ATC Vector (Rust/WASM) • Weather Radar &copy; IEM/NOAA',
      maxZoom: 14
    }).addTo(map);

    const fullRouteCoords = ROUTE_WAYPOINTS.map((w) => [w.lat, w.lon]);
    routePlannedLine = L.polyline(fullRouteCoords, {
      color: THEMES[state.themeKey].accent,
      weight: 2.5,
      dashArray: '6 8',
      opacity: 0.65
    }).addTo(map);

    routeFlownLine = L.polyline([], {
      color: THEMES[state.themeKey].accent2,
      weight: 3.5,
      opacity: 0.95
    }).addTo(map);

    addAirportMarker(AIRPORTS.PHX, '#38bdf8');
    addAirportMarker(AIRPORTS.IAD, '#10b981');

    waypointGroup = L.layerGroup().addTo(map);
    ROUTE_WAYPOINTS.slice(1, -1).forEach((wp) => {
      L.circleMarker([wp.lat, wp.lon], {
        radius: 3.5,
        color: '#38bdf8',
        weight: 1.5,
        fillColor: '#0c1322',
        fillOpacity: 1
      })
        .bindTooltip(`${wp.id} • ${wp.region}`, {
          direction: 'top',
          offset: [0, -6],
          className: 'wp-tooltip'
        })
        .addTo(waypointGroup);
    });

    landmarkGroup = L.layerGroup().addTo(map);
    renderLandmarkPins();

    trafficGroup = L.layerGroup().addTo(map);

    planeMarker = L.marker(state.planeLatLng, {
      icon: createPlaneIcon(72, 'UAL1017', 'schedule'),
      zIndexOffset: 1000
    }).addTo(map);

    map.on('dragstart', () => {
      if (state.followPlane) {
        state.followPlane = false;
        updateFollowButtonUI();
      }
    });

    setTimeout(() => {
      map.invalidateSize();
      map.fitBounds(routePlannedLine.getBounds(), { padding: [45, 45] });
    }, 150);
  }

  function renderLandmarkPins() {
    if (!landmarkGroup) return;
    landmarkGroup.clearLayers();
    const theme = THEMES[state.themeKey];

    ROUTE_LANDMARKS.forEach((lm) => {
      const pinIcon = L.divIcon({
        className: '',
        html: `
          <div class="w-7 h-7 -translate-x-1/2 -translate-y-1/2 rounded-full bg-[#0c1322]/92 border flex items-center justify-center text-sm shadow-lg hover:scale-125 transition-transform cursor-pointer"
               style="border-color: ${theme.accent}; box-shadow: 0 0 10px ${theme.glow};">
            ${lm.emoji}
          </div>
        `,
        iconSize: [0, 0]
      });

      L.marker([lm.lat, lm.lon], { icon: pinIcon })
        .bindTooltip(`${lm.emoji} ${lm.name}`, { direction: 'top', offset: [0, -14], className: 'wp-tooltip' })
        .bindPopup(`
          <div class="text-xs space-y-1.5 max-w-[220px]">
            <div class="flex items-center justify-between gap-2">
              <span class="font-bold text-white">${lm.emoji} ${lm.name}</span>
            </div>
            <div class="inline-block px-1.5 py-0.5 rounded text-[10px] font-mono font-bold" style="background:${theme.soft}; color:${theme.accent}; border: 1px solid ${theme.border};">
              ${lm.side}
            </div>
            <p class="text-slate-300 leading-relaxed text-[11px]">${lm.vibe}</p>
          </div>
        `)
        .addTo(landmarkGroup);
    });

    renderLandmarksSidebar();
  }

  function renderLandmarksSidebar() {
    const el = document.getElementById('landmarksList');
    if (!el) return;
    el.innerHTML = ROUTE_LANDMARKS.map((lm) => `
      <button onclick="zoomToLandmark('${lm.id}')"
        class="w-full text-left flex items-start gap-2.5 px-2.5 py-2 rounded-xl bg-radar-bg/80 hover:bg-slate-800/90 border border-radar-border hover:border-slate-600 transition-all">
        <span class="text-lg leading-none mt-0.5">${lm.emoji}</span>
        <div class="min-w-0 flex-1">
          <div class="flex items-center justify-between gap-1.5">
            <span class="text-xs font-semibold text-slate-100 truncate">${lm.name}</span>
            <span class="text-[9px] font-mono px-1.5 py-0.5 rounded bg-radar-card text-slate-400 shrink-0">${lm.side}</span>
          </div>
          <div class="text-[11px] text-slate-400 line-clamp-1 mt-0.5">${lm.vibe}</div>
        </div>
      </button>
    `).join('');
  }

  function updateClocks() {
    const now = new Date();
    try {
      document.getElementById('clockPhx').textContent = now.toLocaleTimeString('en-US', {
        timeZone: 'America/Phoenix', hour: '2-digit', minute: '2-digit'
      });
      document.getElementById('clockIad').textContent = now.toLocaleTimeString('en-US', {
        timeZone: 'America/New_York', hour: '2-digit', minute: '2-digit'
      });
      document.getElementById('clockUtc').textContent = now.toLocaleTimeString('en-GB', {
        timeZone: 'UTC', hour: '2-digit', minute: '2-digit'
      }) + 'Z';
    } catch (_e) {
      // ignore if timezone unavailable
    }
  }

  function setFeedBadge(mode, text) {
    const badge = document.getElementById('feedStatusBadge');
    const dot = document.getElementById('feedStatusDot');
    const label = document.getElementById('feedStatusText');
    label.textContent = text;
    if (mode === 'live') {
      badge.className = 'inline-flex items-center gap-1.5 px-2 py-0.5 rounded-full text-[10px] font-board font-semibold bg-emerald-500/15 text-emerald-300 border border-emerald-400/30 uppercase tracking-wider';
      dot.className = 'w-1.5 h-1.5 rounded-full bg-emerald-400 animate-pulse';
    } else if (mode === 'inbound' || mode === 'preview') {
      badge.className = 'inline-flex items-center gap-1.5 px-2 py-0.5 rounded-full text-[10px] font-board font-semibold bg-amber-500/15 text-amber-300 border border-amber-400/30 uppercase tracking-wider';
      dot.className = 'w-1.5 h-1.5 rounded-full bg-amber-400 animate-pulse';
    } else {
      badge.className = 'inline-flex items-center gap-1.5 px-2 py-0.5 rounded-full text-[10px] font-board font-semibold bg-cyan-500/15 text-cyan-300 border border-cyan-400/30 uppercase tracking-wider';
      dot.className = 'w-1.5 h-1.5 rounded-full bg-cyan-400 animate-pulse';
    }
  }

  function updateWasmBadges() {
    const el = document.getElementById('valWasmEngine');
    if (el) {
      el.textContent = `🦀 ${BOOT.engine.name} v${BOOT.engine.version} • ${engineStats.lastFrameMs.toFixed(2)} ms/tick`;
    }
    const badge = document.getElementById('wasmStatusBadge');
    if (badge) {
      const kb = (engineStats.wasmBytes / 1024).toFixed(0);
      badge.title = `${BOOT.engine.name} v${BOOT.engine.version} (${kb} KiB .wasm) — ${engineStats.totalFrames} frames computed in Rust`;
    }
  }

  function updateFlightDisplay() {
    if (!wasmExports || !planeMarker) return;
    updateClocks();

    const frame = wasmComputeFrame({
      nowMs: Date.now(),
      isScrubbing: state.isScrubbing,
      isPlayingSim: state.isPlayingSim,
      scrubFraction: state.scrubFraction,
      leg: state.leg,
      callsign: state.callsign,
      liveAdsb: state.liveAdsbData,
      liveSource: state.liveSource
    });

    if (!state.isScrubbing && !state.isPlayingSim) {
      document.getElementById('flightScrubber').value = frame.scrubberValue;
    }

    document.getElementById('hudScrubLabel').textContent = frame.scrubLabel;
    document.getElementById('hudElapsed').textContent = frame.hudElapsed;
    document.getElementById('hudEta').textContent = frame.hudEta;
    document.getElementById('hudLocationBadge').textContent = frame.regionText;
    document.getElementById('hudPhaseText').textContent = frame.phaseLabel;

    if (frame.useLive) {
      state.planeTrail.push([frame.lat, frame.lon]);
      if (state.planeTrail.length > 300) state.planeTrail.shift();
      routeFlownLine.setLatLngs(state.planeTrail);
    } else {
      routeFlownLine.setLatLngs(frame.flownCoords);
    }

    // SVG vertical flight profile from Rust
    const svg = frame.verticalSvg;
    const profLineEl = document.getElementById('profLine');
    const profAreaEl = document.getElementById('profArea');
    const profFlownEl = document.getElementById('profFlownLine');
    const dot = document.getElementById('profPlaneDot');
    if (profLineEl && profAreaEl && profFlownEl && dot) {
      profLineEl.setAttribute('d', svg.dLine);
      profAreaEl.setAttribute('d', svg.dArea);
      profFlownEl.setAttribute('d', svg.dFlown);
      dot.setAttribute('cx', svg.dotX.toFixed(1));
      dot.setAttribute('cy', svg.dotY.toFixed(1));
    }

    setFeedBadge(frame.feedBadgeMode, frame.feedBadgeText);

    state.planeLatLng = [frame.lat, frame.lon];
    state.planeHeading = frame.hdg;
    planeMarker.setLatLng(state.planeLatLng);
    planeMarker.setIcon(createPlaneIcon(frame.hdg, frame.tagText, frame.iconMode));

    if (state.followPlane && map) {
      map.panTo(state.planeLatLng, { animate: true, duration: 0.6 });
    }

    document.getElementById('valAlt').textContent = frame.altDisplay;
    document.getElementById('valAltSub').textContent = frame.altSub;
    document.getElementById('valSpeed').textContent = frame.speedDisplay;
    document.getElementById('valSpeedSub').textContent = frame.speedSub;
    document.getElementById('valHeading').textContent = frame.headingDisplay;
    document.getElementById('valCoords').textContent = frame.coordsDisplay;
    document.getElementById('valDistRem').textContent = frame.distRemDisplay;
    document.getElementById('valDistFlown').textContent = frame.distFlownDisplay;
    document.getElementById('valVerticalRate').textContent = frame.vsText;
    document.getElementById('valTransponder').textContent = frame.transponderText;
    document.getElementById('valLastSync').textContent = new Date().toLocaleTimeString();

    const cartEl = document.getElementById('drinkStatusBadge');
    if (cartEl) cartEl.textContent = frame.drinkStatus;

    state.currentNextLandmark = frame.nextLandmark;
    document.getElementById('nextLandmarkEmoji').textContent = frame.nextLandmark.emoji;
    document.getElementById('nextLandmarkTitle').textContent = frame.nextLandmark.name;
    document.getElementById('nextLandmarkSide').textContent = frame.nextLandmark.side;
    document.getElementById('nextLandmarkVibe').textContent = frame.nextLandmark.vibe;
    document.getElementById('nextLandmarkDist').textContent = `${frame.nextLandmark.distMi.toLocaleString()} mi from aircraft • Click to view ↗`;

    document.getElementById('journeyPercent').textContent = `${frame.journeyPercent}%`;
    document.getElementById('journeyTimeline').innerHTML = frame.journeySteps.map((s) => {
      const dotColor = s.done
        ? 'bg-emerald-400 border-emerald-400'
        : s.active
          ? 'bg-sky-400 border-sky-300 ring-4 ring-sky-500/25'
          : 'bg-radar-bg border-slate-600';
      const titleColor = s.active ? 'text-sky-300 font-bold' : s.done ? 'text-slate-200 font-medium' : 'text-slate-400';
      return `
        <li class="ml-5">
          <span class="absolute -left-[6.5px] mt-1 w-3 h-3 rounded-full border-2 ${dotColor}"></span>
          <div class="text-xs ${titleColor}">${s.title}</div>
          <div class="text-[11px] font-mono text-slate-500 mt-0.5">${s.time}</div>
        </li>
      `;
    }).join('');

    lastShareText = frame.shareStatusText;
    updateWasmBadges();
  }

  async function fetchNwsWeather(icao, key) {
    try {
      const res = await fetch(`https://api.weather.gov/stations/${icao}/observations/latest`, {
        headers: { Accept: 'application/geo+json' }
      });
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
      const rawText = await res.text();
      const w = wasmDecodeNws(rawText);
      if (w.error) throw new Error(w.error);

      document.getElementById(`wx${key}Temp`).textContent = w.tempDisplay;
      document.getElementById(`wx${key}Wind`).textContent = w.windDisplay;
      document.getElementById(`wx${key}Baro`).textContent = w.baroDisplay;
      document.getElementById(`wx${key}Cond`).textContent = w.condition;
      const catEl = document.getElementById(`wx${key}Cat`);
      catEl.textContent = w.cat;
      catEl.className = `px-2 py-0.5 rounded-md text-[10px] font-mono font-bold border ${w.catClass}`;
    } catch (_err) {
      document.getElementById(`wx${key}Cond`).textContent = 'Live NWS station temporarily unavailable';
    }
  }

  async function pollLiveAdsb() {
    const cs = state.callsign.trim().toUpperCase();
    if (!cs) return;

    if (state.proxyUrl) {
      try {
        const cleanProxy = state.proxyUrl.replace(/\/$/, '');
        const res = await fetch(`${cleanProxy}/v2/callsign/${encodeURIComponent(cs)}`);
        if (res.ok) {
          const text = await res.text();
          const parsed = wasmParseAdsbLol(text, state.planeHeading);
          if (parsed && parsed.lat != null && parsed.lon != null) {
            state.liveAdsbData = parsed;
            state.liveSource = 'adsb.lol';
            updateFlightDisplay();
          } else {
            state.liveAdsbData = null;
          }
          await fetchLiveNearbyTraffic(cleanProxy, cs);
          return;
        }
      } catch (_err) {
        state.liveAdsbData = null;
      }
    }

    if (state.useOpenSky) {
      try {
        const url = 'https://opensky-network.org/api/states/all?lamin=31.5&lomin=-114.0&lamax=41.5&lomax=-75.5';
        const res = await fetch(url);
        if (res.ok) {
          const text = await res.text();
          const parsed = wasmParseOpensky(text, cs, state.planeHeading);
          if (parsed && parsed.lat != null && parsed.lon != null) {
            state.liveAdsbData = parsed;
            state.liveSource = 'opensky';
            updateFlightDisplay();
            return;
          }
        }
      } catch (_err) {
        // OpenSky anonymous rate limit fallback
      }
    }

    state.liveAdsbData = null;
    renderAmbientTraffic();
  }

  async function fetchLiveNearbyTraffic(cleanProxy, targetCallsign) {
    try {
      const [phxRes, iadRes] = await Promise.all([
        fetch(`${cleanProxy}/v2/point/${AIRPORTS.PHX.lat}/${AIRPORTS.PHX.lon}/30`).then((r) => r.json()),
        fetch(`${cleanProxy}/v2/point/${AIRPORTS.IAD.lat}/${AIRPORTS.IAD.lon}/30`).then((r) => r.json())
      ]);
      const phxList = (phxRes.ac || []).map((a) => ({ ...a, hub: 'PHX' }));
      const iadList = (iadRes.ac || []).map((a) => ({ ...a, hub: 'IAD' }));
      const combined = [...phxList, ...iadList].filter(
        (a) => a.lat != null && a.lon != null && (a.flight || '').trim().toUpperCase() !== targetCallsign
      );

      trafficGroup.clearLayers();
      combined.slice(0, 80).forEach((a) => {
        const cs = (a.flight || a.hex || 'UNK').trim();
        const alt = a.alt_baro === 'ground' ? 'GND' : `${Number(a.alt_baro || 0).toLocaleString()} ft`;
        L.circleMarker([a.lat, a.lon], {
          radius: 3.5,
          color: a.hub === 'PHX' ? '#7dd3fc' : '#6ee7b7',
          fillColor: '#0c1322',
          fillOpacity: 0.9,
          weight: 1.5
        })
          .bindPopup(`<div class="font-mono text-xs"><strong>${cs}</strong> (${a.t || 'AC'})<br/>Alt: ${alt} • GS: ${a.gs ? Math.round(a.gs) + ' kt' : '--'}</div>`)
          .addTo(trafficGroup);
      });

      const badge = document.getElementById('trafficModeBadge');
      badge.textContent = `LIVE (${combined.length} AC)`;
      badge.className = 'px-2 py-0.5 rounded-full text-[10px] font-mono bg-emerald-500/15 text-emerald-300 border border-emerald-400/30';
      document.getElementById('trafficSummaryText').textContent = `Live ADS-B traffic within 30 NM of PHX (${phxList.length}) and IAD (${iadList.length}).`;

      document.getElementById('nearbyTrafficList').innerHTML = combined.slice(0, 12).map((a) => `
        <div class="flex items-center justify-between px-2.5 py-1.5 rounded-xl bg-radar-bg/80 border border-radar-border text-[11px] font-mono">
          <div>
            <span class="font-bold text-slate-200">${(a.flight || a.hex).trim()}</span>
            <span class="text-slate-500 ml-1">${a.t || ''}</span>
          </div>
          <div class="text-right">
            <span class="${a.hub === 'PHX' ? 'text-sky-400' : 'text-emerald-400'}">${a.hub}</span>
            <span class="text-slate-400 ml-2">${a.alt_baro === 'ground' ? 'GND' : (a.alt_baro || '?') + 'ft'}</span>
          </div>
        </div>
      `).join('');
    } catch (_e) {
      renderAmbientTraffic();
    }
  }

  function renderAmbientTraffic() {
    if (!trafficGroup || !wasmExports) return;
    state.simTrafficPhase += 0.004;
    const points = wasmStepAmbientTraffic(state.simTrafficPhase);
    trafficGroup.clearLayers();

    points.forEach((t) => {
      const color = t.hub === 'PHX' ? '#7dd3fc' : '#6ee7b7';
      const miniPlane = L.divIcon({
        className: '',
        html: `<div style="transform: rotate(${t.hdg}deg); opacity: 0.75;">
          <svg width="14" height="14" viewBox="0 0 24 24" fill="${color}">
            <path d="M12 2l1.2 6.8 6.8 4v1.8l-6.8-2-.2 4.4 2.2 1.6V20l-3.2-1-3.2 1v-1.4l2.2-1.6-.2-4.4-6.8 2v-1.8l6.8-4z"/>
          </svg>
        </div>`,
        iconSize: [14, 14],
        iconAnchor: [7, 7]
      });

      L.marker([t.lat, t.lon], { icon: miniPlane })
        .bindPopup(`<div class="font-mono text-xs"><strong>${t.cs}</strong> (${t.type})<br/>${t.status} • ${t.alt.toLocaleString()} ft • ${t.gs} kt<br/><span class="text-amber-300 text-[10px]">Ambient Sim Traffic (Rust/WASM)</span></div>`)
        .addTo(trafficGroup);
    });

    document.getElementById('nearbyTrafficList').innerHTML = points.map((t) => `
      <div class="flex items-center justify-between px-2.5 py-1.5 rounded-xl bg-radar-bg/80 border border-radar-border text-[11px] font-mono">
        <div>
          <span class="font-bold text-slate-200">${t.cs}</span>
          <span class="text-slate-500 ml-1">${t.type}</span>
        </div>
        <div class="text-right">
          <span class="${t.hub === 'PHX' ? 'text-sky-400' : 'text-emerald-400'}">${t.status}</span>
          <span class="text-slate-400 ml-2">${t.alt.toLocaleString()}ft</span>
        </div>
      </div>
    `).join('');
  }

  function playTerminalChime() {
    try {
      const AudioCtx = window.AudioContext || window.webkitAudioContext;
      if (!AudioCtx) return;
      const ctx = new AudioCtx();
      const notes = [
        { freq: 659.25, start: 0.0, dur: 0.48 },
        { freq: 523.25, start: 0.24, dur: 0.48 },
        { freq: 783.99, start: 0.48, dur: 0.9 }
      ];
      notes.forEach((n) => {
        const osc = ctx.createOscillator();
        const harmonic = ctx.createOscillator();
        const gain = ctx.createGain();
        osc.type = 'sine';
        harmonic.type = 'triangle';
        osc.frequency.setValueAtTime(n.freq, ctx.currentTime + n.start);
        harmonic.frequency.setValueAtTime(n.freq * 2, ctx.currentTime + n.start);

        gain.gain.setValueAtTime(0.0001, ctx.currentTime + n.start);
        gain.gain.exponentialRampToValueAtTime(0.14, ctx.currentTime + n.start + 0.025);
        gain.gain.exponentialRampToValueAtTime(0.0001, ctx.currentTime + n.start + n.dur);

        osc.connect(gain);
        harmonic.connect(gain);
        gain.connect(ctx.destination);

        osc.start(ctx.currentTime + n.start);
        harmonic.start(ctx.currentTime + n.start);
        osc.stop(ctx.currentTime + n.start + n.dur + 0.05);
        harmonic.stop(ctx.currentTime + n.start + n.dur + 0.05);
      });
    } catch (_e) {
      // ignore autoplay restrictions
    }
  }

  function showToast(msg) {
    const box = document.getElementById('toastBox');
    document.getElementById('toastMessage').textContent = msg;
    box.classList.remove('opacity-0', '-translate-y-2');
    box.classList.add('opacity-100', 'translate-y-0');
    clearTimeout(toastTimeout);
    toastTimeout = setTimeout(() => {
      box.classList.add('opacity-0', '-translate-y-2');
      box.classList.remove('opacity-100', 'translate-y-0');
    }, 2800);
  }

  function triggerPaAnnouncement() {
    playTerminalChime();
    if (!PA_ANNOUNCEMENTS.length) return;
    paIdx = (paIdx + 1) % PA_ANNOUNCEMENTS.length;
    const ticker = document.getElementById('paTickerText');
    if (ticker) {
      ticker.textContent = PA_ANNOUNCEMENTS[paIdx];
      ticker.classList.remove('flap-tick');
      void ticker.offsetWidth;
      ticker.classList.add('flap-tick');
    }
    showToast(`🔔 PA: ${PA_ANNOUNCEMENTS[paIdx]}`);
  }

  function updateFollowButtonUI() {
    const btn = document.getElementById('btnFollowCam');
    if (state.followPlane) {
      btn.className = 'px-2.5 py-1.5 rounded-xl text-xs font-semibold bg-sky-500/25 backdrop-blur-md border border-sky-400 text-sky-200 shadow-lg transition-all flex items-center gap-1.5';
    } else {
      btn.className = 'px-2.5 py-1.5 rounded-xl text-xs font-medium bg-radar-panel/90 backdrop-blur-md border border-radar-border text-slate-300 hover:border-sky-400/50 shadow-lg transition-all flex items-center gap-1.5';
    }
  }

  function focusCamera(target) {
    if (!map) return;
    if (target === 'plane') {
      state.followPlane = true;
      map.setView(state.planeLatLng, Math.max(map.getZoom(), 7), { animate: true });
    } else if (target === 'route') {
      state.followPlane = false;
      map.fitBounds(routePlannedLine.getBounds(), { padding: [45, 45], animate: true });
    } else if (target === 'phx') {
      state.followPlane = false;
      map.setView([AIRPORTS.PHX.lat, AIRPORTS.PHX.lon], 10, { animate: true });
    } else if (target === 'iad') {
      state.followPlane = false;
      map.setView([AIRPORTS.IAD.lat, AIRPORTS.IAD.lon], 10, { animate: true });
    }
    updateFollowButtonUI();
  }

  function toggleWeatherRadar() {
    state.radarVisible = !state.radarVisible;
    const btn = document.getElementById('btnToggleRadar');
    if (state.radarVisible) {
      nexradLayer.addTo(map);
      btn.className = 'px-2.5 py-1.5 rounded-xl text-xs font-semibold bg-emerald-500/20 backdrop-blur-md border border-emerald-400/50 text-emerald-300 shadow-lg transition-all flex items-center gap-1.5';
      showToast('Live NEXRAD Weather Radar ON');
    } else {
      map.removeLayer(nexradLayer);
      btn.className = 'px-2.5 py-1.5 rounded-xl text-xs font-medium bg-radar-panel/90 backdrop-blur-md border border-radar-border text-slate-400 shadow-lg transition-all flex items-center gap-1.5';
      showToast('NEXRAD Weather Radar OFF');
    }
  }

  function toggleWaypoints() {
    state.waypointsVisible = !state.waypointsVisible;
    const btn = document.getElementById('btnToggleWaypoints');
    if (state.waypointsVisible) {
      waypointGroup.addTo(map);
      btn.className = 'px-2.5 py-1.5 rounded-xl text-xs font-medium bg-sky-500/20 backdrop-blur-md border border-sky-400/40 text-sky-200 shadow-lg transition-all';
    } else {
      map.removeLayer(waypointGroup);
      btn.className = 'px-2.5 py-1.5 rounded-xl text-xs font-medium bg-radar-panel/90 backdrop-blur-md border border-radar-border text-slate-400 shadow-lg transition-all';
    }
  }

  function toggleLandmarks() {
    state.landmarksVisible = !state.landmarksVisible;
    const btn = document.getElementById('btnToggleLandmarks');
    if (state.landmarksVisible) {
      landmarkGroup.addTo(map);
      btn.className = 'px-2.5 py-1.5 rounded-xl text-xs font-semibold backdrop-blur-md border shadow-lg transition-all theme-btn-active flex items-center gap-1';
      showToast('Window-Seat Landmarks ON');
    } else {
      map.removeLayer(landmarkGroup);
      btn.className = 'px-2.5 py-1.5 rounded-xl text-xs font-medium bg-radar-panel/90 backdrop-blur-md border border-radar-border text-slate-400 shadow-lg transition-all flex items-center gap-1';
      showToast('Window-Seat Landmarks OFF');
    }
  }

  function toggleTrafficLayer() {
    state.trafficVisible = !state.trafficVisible;
    const btn = document.getElementById('btnToggleTraffic');
    if (state.trafficVisible) {
      trafficGroup.addTo(map);
      btn.className = 'px-2.5 py-1.5 rounded-xl text-xs font-medium bg-sky-500/20 backdrop-blur-md border border-sky-400/40 text-sky-200 shadow-lg transition-all';
    } else {
      map.removeLayer(trafficGroup);
      btn.className = 'px-2.5 py-1.5 rounded-xl text-xs font-medium bg-radar-panel/90 backdrop-blur-md border border-radar-border text-slate-400 shadow-lg transition-all';
    }
  }

  function cycleBaseMap() {
    state.mapStyleIdx = (state.mapStyleIdx + 1) % BASE_MAPS.length;
    const style = BASE_MAPS[state.mapStyleIdx];

    if (baseTileLayer) {
      map.removeLayer(baseTileLayer);
      baseTileLayer = null;
    }

    if (style.id === 'vector') {
      if (vectorBaseGroup && !map.hasLayer(vectorBaseGroup)) {
        vectorBaseGroup.addTo(map);
      }
    } else {
      if (vectorBaseGroup && map.hasLayer(vectorBaseGroup)) {
        map.removeLayer(vectorBaseGroup);
      }
      baseTileLayer = L.tileLayer(style.url, {
        attribution: style.attr,
        maxZoom: 18,
        className: style.className || ''
      }).addTo(map);
      baseTileLayer.bringToBack();
    }

    document.getElementById('btnCycleMapStyle').textContent = style.name;
    showToast(`Map layer: ${style.name}`);
  }

  function applyTheme(themeKey) {
    const theme = THEMES[themeKey] || THEMES.skydrink;
    if (!theme) return;
    state.themeKey = themeKey;
    const root = document.documentElement;
    root.style.setProperty('--accent', theme.accent);
    root.style.setProperty('--accent-2', theme.accent2);
    root.style.setProperty('--accent-glow', theme.glow);
    root.style.setProperty('--accent-soft', theme.soft);
    root.style.setProperty('--accent-border', theme.border);

    document.querySelectorAll('[data-theme-btn]').forEach((btn) => {
      if (btn.getAttribute('data-theme-btn') === themeKey) {
        btn.classList.add('ring-2', 'ring-white/80');
        btn.classList.remove('opacity-75');
      } else {
        btn.classList.remove('ring-2', 'ring-white/80');
        btn.classList.add('opacity-75');
      }
    });

    const stop1 = document.getElementById('profGradStop1');
    const stop2 = document.getElementById('profGradStop2');
    if (stop1) stop1.setAttribute('stop-color', theme.accent);
    if (stop2) stop2.setAttribute('stop-color', theme.accent);
    const profLine = document.getElementById('profLine');
    const profFlown = document.getElementById('profFlownLine');
    const profDot = document.getElementById('profPlaneDot');
    if (profLine) profLine.setAttribute('stroke', theme.accent);
    if (profFlown) profFlown.setAttribute('stroke', theme.accent2);
    if (profDot) profDot.setAttribute('stroke', theme.accent);
    if (routePlannedLine) routePlannedLine.setStyle({ color: theme.accent });
    if (routeFlownLine) routeFlownLine.setStyle({ color: theme.accent2 });
    if (vectorCoastPoly) vectorCoastPoly.setStyle({ color: theme.accent });
    renderLandmarkPins();
    updateFlightDisplay();
    showToast(`Vibe switched: ${theme.name}`);
  }

  function updateExternalLinksForCallsign(cs) {
    const clean = cs.trim().toUpperCase();
    const fa = document.getElementById('linkFlightAware');
    const faTxt = document.getElementById('linkFlightAwareText');
    const adsbTxt = document.getElementById('linkAdsbLolText');
    const fr = document.getElementById('linkFr24');
    const frTxt = document.getElementById('linkFr24Text');
    if (fa) fa.href = `https://www.flightaware.com/live/flight/${encodeURIComponent(clean)}`;
    if (faTxt) faTxt.textContent = `FlightAware — ${clean} Live Status`;
    if (adsbTxt) adsbTxt.textContent = `adsb.lol Unfiltered Radar (Search ${clean})`;
    if (fr) fr.href = `https://www.flightradar24.com/${encodeURIComponent(clean)}`;
    if (frTxt) frTxt.textContent = `Flightradar24 — ${clean}`;
  }

  function handleQuickFlightSubmit(event) {
    event.preventDefault();
    const input = document.getElementById('quickFlightInput');
    const raw = wasmSanitizeCallsign(input.value || '');
    if (!raw) {
      showToast('Enter an ICAO flight callsign (e.g. UAL1017, DAL42)');
      return;
    }
    if (raw === 'UAL1017') { switchLeg('outbound'); return; }
    if (raw === 'UAL709') { switchLeg('inbound'); return; }

    state.leg = 'custom';
    state.callsign = raw;
    state.liveAdsbData = null;
    state.planeTrail = [];

    document.getElementById('inputCallsign').value = raw;
    document.getElementById('quickFlightInput').value = raw;
    document.getElementById('headerFlightTitle').textContent = raw;
    document.getElementById('headerSubtitle').textContent = `Custom Target (${raw}) • Searching Live ADS-B Feed`;
    document.getElementById('inboundBanner').classList.add('hidden');

    document.getElementById('btnModeOutbound').className = 'px-2 py-1 rounded-lg text-[11px] font-medium text-slate-400 hover:text-slate-200 transition-all border border-transparent';
    document.getElementById('btnModeInbound').className = 'px-2 py-1 rounded-lg text-[11px] font-medium text-slate-400 hover:text-slate-200 transition-all border border-transparent';

    updateExternalLinksForCallsign(raw);
    updateFlightDisplay();
    pollLiveAdsb();
    showToast(`🍸 Hunting live transponder for ${raw}...`);
  }

  function switchLeg(leg) {
    state.leg = leg;
    state.liveAdsbData = null;
    state.planeTrail = [];
    const btnOut = document.getElementById('btnModeOutbound');
    const btnIn = document.getElementById('btnModeInbound');
    const banner = document.getElementById('inboundBanner');

    if (leg === 'inbound') {
      state.callsign = 'UAL709';
      document.getElementById('inputCallsign').value = 'UAL709';
      document.getElementById('quickFlightInput').value = 'UAL709';
      document.getElementById('headerFlightTitle').textContent = 'UAL709';
      document.getElementById('headerSubtitle').textContent = 'INBOUND ARRIVAL ▸ PHX GATE E9 (TURNAROUND FOR UAL1017)';
      btnIn.className = 'px-2 py-1 rounded-lg text-[11px] font-signage tracking-wider uppercase font-bold transition-all bg-amber-500/20 text-amber-300 border border-amber-400/30';
      btnOut.className = 'px-2 py-1 rounded-lg text-[11px] font-signage tracking-wider uppercase font-semibold text-slate-400 hover:text-slate-200 transition-all border border-transparent';
      banner.classList.remove('hidden');
      updateExternalLinksForCallsign('UAL709');
      focusCamera('phx');
      showToast('Switched to Inbound Aircraft (UAL709)');
    } else {
      state.callsign = 'UAL1017';
      document.getElementById('inputCallsign').value = 'UAL1017';
      document.getElementById('quickFlightInput').value = 'UAL1017';
      document.getElementById('headerFlightTitle').textContent = 'UAL1017';
      document.getElementById('headerSubtitle').textContent = 'B739 • PHX ▸ IAD (GATE D24) • 1,954 MI';
      btnOut.className = 'px-2 py-1 rounded-lg text-[11px] font-signage tracking-wider uppercase font-bold transition-all border theme-btn-active';
      btnIn.className = 'px-2 py-1 rounded-lg text-[11px] font-signage tracking-wider uppercase font-semibold text-slate-400 hover:text-slate-200 transition-all border border-transparent';
      banner.classList.add('hidden');
      updateExternalLinksForCallsign('UAL1017');
      focusCamera('route');
      showToast('Tracking Buddy Flight (UAL1017)');
    }
    updateFlightDisplay();
    pollLiveAdsb();
  }

  function switchSidebarTab(tab) {
    ['telemetry', 'airports', 'journey'].forEach((t) => {
      const cap = t.charAt(0).toUpperCase() + t.slice(1);
      const btn = document.getElementById(`tabBtn${cap}`);
      const panel = document.getElementById(`tabPanel${cap}`);
      if (t === tab) {
        btn.className = 'py-2 px-2 rounded-xl font-signage uppercase tracking-wider text-sm font-bold border transition-all theme-btn-active';
        panel.classList.remove('hidden');
      } else {
        btn.className = 'py-2 px-2 rounded-xl font-signage uppercase tracking-wider text-sm font-semibold text-slate-400 hover:text-slate-200 border border-transparent transition-all';
        panel.classList.add('hidden');
      }
    });
  }

  function zoomToLandmark(id) {
    const lm = ROUTE_LANDMARKS.find((item) => item.id === id);
    if (!lm || !map) return;
    state.followPlane = false;
    updateFollowButtonUI();
    if (!state.landmarksVisible) toggleLandmarks();
    map.setView([lm.lat, lm.lon], 8, { animate: true });
    showToast(`${lm.emoji} ${lm.name} — ${lm.side}`);
  }

  function zoomToNextLandmark() {
    if (state.currentNextLandmark) zoomToLandmark(state.currentNextLandmark.id);
  }

  function toggleTimePlay() {
    state.isPlayingSim = !state.isPlayingSim;
    const btn = document.getElementById('btnPlaySim');
    if (state.isPlayingSim) {
      state.isScrubbing = true;
      if (state.scrubFraction >= 0.99) state.scrubFraction = 0;
      btn.textContent = '⏸ Pause';
      btn.className = 'px-2 py-1 rounded-lg text-[11px] font-mono font-semibold bg-amber-500/20 border border-amber-400/50 text-amber-300 transition-all';
      simTimer = setInterval(() => {
        state.scrubFraction += 0.006;
        if (state.scrubFraction >= 1) {
          state.scrubFraction = 1;
          toggleTimePlay();
        }
        document.getElementById('flightScrubber').value = Math.round(state.scrubFraction * 1000);
        updateFlightDisplay();
      }, 80);
    } else {
      clearInterval(simTimer);
      btn.textContent = '▶ Preview 60×';
      btn.className = 'px-2 py-1 rounded-lg text-[11px] font-mono font-semibold bg-radar-card hover:bg-slate-800 border border-radar-border text-slate-200 transition-all';
    }
  }

  function snapToRealTime() {
    if (state.isPlayingSim) toggleTimePlay();
    state.isScrubbing = false;
    updateFlightDisplay();
    showToast('Snapped to Real-Time Flight Clock');
  }

  function openSettingsModal() {
    const m = document.getElementById('settingsModal');
    m.classList.remove('hidden');
    m.classList.add('flex');
  }

  function closeSettingsModal() {
    const m = document.getElementById('settingsModal');
    m.classList.add('hidden');
    m.classList.remove('flex');
  }

  function saveFeedSettings() {
    const sanitized = wasmSanitizeCallsign(document.getElementById('inputCallsign').value || '');
    state.callsign = sanitized || 'UAL1017';
    state.proxyUrl = document.getElementById('inputProxyUrl').value.trim();
    state.useOpenSky = document.getElementById('chkOpenSky').checked;
    document.getElementById('headerFlightTitle').textContent = state.callsign;
    document.getElementById('quickFlightInput').value = state.callsign;
    updateExternalLinksForCallsign(state.callsign);
    closeSettingsModal();
    showToast(`Polling live feed for ${state.callsign}...`);
    pollLiveAdsb();
  }

  function copyTextSafe(text, successMsg) {
    if (navigator.clipboard && navigator.clipboard.writeText) {
      navigator.clipboard.writeText(text).then(
        () => showToast(successMsg),
        () => fallbackCopy(text, successMsg)
      );
      return;
    }
    fallbackCopy(text, successMsg);
  }

  function fallbackCopy(text, successMsg) {
    try {
      const ta = document.createElement('textarea');
      ta.value = text;
      ta.style.position = 'fixed';
      ta.style.left = '-9999px';
      document.body.appendChild(ta);
      ta.select();
      document.execCommand('copy');
      document.body.removeChild(ta);
      showToast(successMsg);
    } catch (_e) {
      showToast('Could not copy automatically');
    }
  }

  function copyStatusUpdate() {
    copyTextSafe(lastShareText || 'get in nerd, we\'re skydrinking.', 'Copied skydrinking flight update!');
  }

  function copyWorkerSnippet() {
    const workerCode = `export default {
  async fetch(request) {
    const url = new URL(request.url);
    if (!url.pathname.startsWith('/v2/')) return new Response('Forbidden', { status: 403 });
    const upstream = await fetch(\`https://api.adsb.lol\${url.pathname}\${url.search}\`, {
      headers: { 'User-Agent': 'ual1017-tracker/1.0' }
    });
    const headers = new Headers(upstream.headers);
    headers.set('Access-Control-Allow-Origin', '*');
    return new Response(upstream.body, { status: upstream.status, headers });
  }
};`;
    copyTextSafe(workerCode, 'Copied Cloudflare Worker JS!');
  }

  // Expose inline HTML handlers globally
  Object.assign(window, {
    switchLeg,
    handleQuickFlightSubmit,
    applyTheme,
    triggerPaAnnouncement,
    copyStatusUpdate,
    openSettingsModal,
    closeSettingsModal,
    saveFeedSettings,
    copyWorkerSnippet,
    focusCamera,
    toggleWeatherRadar,
    toggleWaypoints,
    toggleLandmarks,
    toggleTrafficLayer,
    cycleBaseMap,
    toggleTimePlay,
    snapToRealTime,
    switchSidebarTab,
    zoomToLandmark,
    zoomToNextLandmark
  });

  async function boot() {
    try {
      await loadWasmCore();
      BOOT = wasmBootstrap();
      THEMES = Object.fromEntries(BOOT.themes.map((t) => [t.key, t]));
      AIRPORTS = BOOT.airports;
      ROUTE_WAYPOINTS = BOOT.routeWaypoints;
      ROUTE_LANDMARKS = BOOT.routeLandmarks;
      PA_ANNOUNCEMENTS = BOOT.paAnnouncements;
      state.planeLatLng = [AIRPORTS.PHX.lat, AIRPORTS.PHX.lon];
      state.currentNextLandmark = ROUTE_LANDMARKS[0];

      engineStats.ready = true;
      engineStats.version = BOOT.engine.version;
      engineStats.bootstrapCounts = {
        themes: BOOT.themes.length,
        waypoints: BOOT.routeWaypoints.length,
        landmarks: BOOT.routeLandmarks.length,
        traffic: BOOT.ambientTraffic.length,
        pa: BOOT.paAnnouncements.length,
        stateLabels: BOOT.usStateLabels.length,
        hubs: BOOT.usAviationHubs.length
      };

      initMap();
      applyTheme(state.themeKey);

      const scrubber = document.getElementById('flightScrubber');
      scrubber.addEventListener('input', (e) => {
        if (state.isPlayingSim) toggleTimePlay();
        state.isScrubbing = true;
        state.scrubFraction = Number(e.target.value) / 1000;
        updateFlightDisplay();
      });

      window.addEventListener('resize', () => {
        if (map) map.invalidateSize();
      });

      updateFlightDisplay();
      renderAmbientTraffic();
      fetchNwsWeather('KPHX', 'Phx');
      fetchNwsWeather('KIAD', 'Iad');
      pollLiveAdsb();

      setInterval(() => {
        if (!state.isPlayingSim) updateFlightDisplay();
      }, 2000);
      setInterval(() => {
        if (!state.proxyUrl) renderAmbientTraffic();
      }, 2500);
      setInterval(pollLiveAdsb, 12000);
      setInterval(() => {
        fetchNwsWeather('KPHX', 'Phx');
        fetchNwsWeather('KIAD', 'Iad');
      }, 180000);
    } catch (err) {
      console.error('skydrinking WASM boot failed:', err);
      const el = document.getElementById('valWasmEngine');
      if (el) el.textContent = 'WASM boot error';
      showToast('Failed to load Rust/WASM radar core');
    }
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', boot);
  } else {
    boot();
  }
})();
