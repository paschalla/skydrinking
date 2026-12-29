/**
 * skydrinking.cargoship.lol v3 — Thin JS/Leaflet Shell over Rust/WASM (`skydrinking-core`)
 * - Full-width dynamic masthead (device-split: desktop map-hover, mobile scroll/tap)
 * - 3 coherent collapsible drawers: Flight, Map, "vibes, bro"
 * - Reusable friend-flight toy via URL query args + Rust/WASM great-circle router
 * - Built-in Cloudflare Pages `/api/adsb/*` proxy for live CORS-free ADS-B radar
 * - Auto-PA chime + Web Speech API TTS on status/phase changes
 */

(function () {
  'use strict';

  const encoder = new TextEncoder();
  const decoder = new TextDecoder();

  let wasmExports = null;
  let BOOT = null;
  let TRIP = null;
  let THEMES = {};
  let PA_ANNOUNCEMENTS = [];

  const isFinePointer = window.matchMedia('(hover: hover) and (pointer: fine)').matches;
  const isDesktopLayout = () => window.innerWidth >= 1024;
  const urlParams = new URLSearchParams(window.location.search);

  const engineStats = {
    ready: false,
    backend: 'rust-wasm',
    version: '0.0.0',
    wasmBytes: 0,
    lastFrameMs: 0,
    totalFrames: 0,
    trip: null,
    mastheadCompact: false,
    openDrawer: null,
    adsbSource: 'proxy',
    paHistory: [],
    lastPaSource: null,
    lastPaModel: null,
    lastPaError: null,
    paInFlight: false,
    chatRoom: 'UAL1017',
    chatCount: 0,
    chatStatus: 'idle',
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

  function wasmSetTrip(req) {
    return withUtf8(JSON.stringify(req), (ptr, len) => {
      wasmExports.wasm_set_trip(ptr, len);
      return readResultJson();
    });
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
    const resp = await fetch('./skydrinking_core.wasm?v=3.1');
    if (!resp.ok) throw new Error(`Failed to fetch WASM (${resp.status})`);
    const bytes = await resp.arrayBuffer();
    engineStats.wasmBytes = bytes.byteLength;
    const { instance } = await WebAssembly.instantiate(bytes, {});
    wasmExports = instance.exports;
  }

  const state = {
    themeKey: 'skydrink',
    leg: 'outbound',
    callsign: 'UAL1017',
    useBuiltinProxy: true,
    useOpenSky: false,
    proxyUrl: '',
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
    currentNextLandmark: null,
    mastheadCompact: false,
    openDrawer: null,
    boardOpen: isDesktopLayout(),
    scrubberCollapsed: false,
    paVoiceEnabled: true,
    muted: urlParams.get('mute') === '1',
    userHasInteracted: false,
    lastFrame: null,
    wxOrigSummary: '',
    wxDestSummary: '',
    paInFlight: false,
    paVariation: 0,
    lastAutoPaMs: 0,
    lastPhaseKey: null,
    lastLiveLocked: false,
    announced100Mi: false,
    lastAnnouncedLandmarkId: null,
    chatNick: '',
    chatMessages: [],
    chatLastId: 0,
    chatLoadedRoom: '',
    chatPolling: false,
    chatPollTick: 0
  };

  const BASE_MAPS = [
    { id: 'vector', name: 'ATC Vector', url: null, attr: 'Built-In ATC Vector (Rust/WASM)' },
    { id: 'osm-dark', name: 'Dark OSM', url: 'https://tile.openstreetmap.org/{z}/{x}/{y}.png', attr: '&copy; OpenStreetMap', className: 'dark-osm-tiles' },
    { id: 'satellite', name: 'Satellite', url: 'https://server.arcgisonline.com/ArcGIS/rest/services/World_Imagery/MapServer/tile/{z}/{y}/{x}', attr: 'Tiles &copy; Esri' },
    { id: 'esri-dark', name: 'Esri Dark', url: 'https://server.arcgisonline.com/ArcGIS/rest/services/Canvas/World_Dark_Gray_Base/MapServer/tile/{z}/{y}/{x}', attr: 'Tiles &copy; Esri' }
  ];

  let map, baseTileLayer, vectorBaseGroup, vectorCoastPoly, nexradLayer;
  let routePlannedLine, routeFlownLine, airportGroup, waypointGroup, landmarkGroup, trafficGroup, planeMarker;
  let lastShareText = '';
  let paIdx = 0;
  let simTimer = null;
  let toastTimeout = null;
  let paBannerTimeout = null;

  // ==================== MASTHEAD (DEVICE-SPLIT SHRINK) ====================
  function setMastheadCompact(compact) {
    state.mastheadCompact = Boolean(compact);
    engineStats.mastheadCompact = state.mastheadCompact;
    const el = document.getElementById('heroMasthead');
    if (el) el.setAttribute('data-compact', state.mastheadCompact ? 'true' : 'false');
    if (map) {
      setTimeout(() => map.invalidateSize(), 300);
    }
  }

  function toggleMasthead() {
    setMastheadCompact(!state.mastheadCompact);
  }

  // ==================== DRAWERS & COLLAPSIBLE PANELS ====================
  function closeAllDrawers() {
    state.openDrawer = null;
    engineStats.openDrawer = null;
    ['flight', 'map', 'chat', 'vibes'].forEach((name) => {
      const cap = name.charAt(0).toUpperCase() + name.slice(1);
      const panel = document.getElementById(`drawer${cap}`);
      const btn = document.getElementById(`btnOpen${cap}`);
      if (panel) panel.classList.add('hidden');
      if (btn) btn.setAttribute('aria-expanded', 'false');
    });
  }

  function toggleDrawer(name) {
    if (state.openDrawer === name) {
      closeAllDrawers();
      return;
    }
    closeAllDrawers();
    hidePaBanner();
    state.openDrawer = name;
    engineStats.openDrawer = name;
    const cap = name.charAt(0).toUpperCase() + name.slice(1);
    const panel = document.getElementById(`drawer${cap}`);
    const btn = document.getElementById(`btnOpen${cap}`);
    if (panel) panel.classList.remove('hidden');
    if (btn) btn.setAttribute('aria-expanded', 'true');
    if (name === 'chat') {
      setChatUnread(false);
      pollChatMessages(state.chatLoadedRoom !== getActiveChatRoom());
      setTimeout(() => {
        const focusEl = state.chatNick ? document.getElementById('chatTextInput') : document.getElementById('chatNickInput');
        if (focusEl) focusEl.focus();
      }, 40);
    }
  }

  function setBoardOpen(open) {
    state.boardOpen = Boolean(open);
    const aside = document.getElementById('telemetrySidebar');
    const btn = document.getElementById('btnToggleBoard');
    const chev = document.getElementById('sheetChevron');
    if (aside) aside.setAttribute('data-open', state.boardOpen ? 'true' : 'false');
    if (btn) btn.setAttribute('aria-expanded', state.boardOpen ? 'true' : 'false');
    if (chev) chev.textContent = state.boardOpen ? '▾' : '▴';
    if (map) setTimeout(() => map.invalidateSize(), 280);
  }

  function toggleBoardPanel() {
    setBoardOpen(!state.boardOpen);
  }

  function toggleScrubber() {
    state.scrubberCollapsed = !state.scrubberCollapsed;
    const card = document.getElementById('scrubberCard');
    const hdr = document.getElementById('scrubberHeaderRow');
    const meta = document.getElementById('scrubberMetaRow');
    const btn = document.getElementById('btnCollapseScrubber');
    if (card) card.setAttribute('data-collapsed', state.scrubberCollapsed ? 'true' : 'false');
    if (hdr) {
      if (state.scrubberCollapsed) {
        hdr.classList.add('mb-0');
        hdr.classList.remove('mb-2');
      } else {
        hdr.classList.remove('mb-0');
        hdr.classList.add('mb-2');
      }
    }
    if (meta) meta.classList.toggle('hidden', state.scrubberCollapsed);
    if (btn) btn.textContent = state.scrubberCollapsed ? '▴' : '▾';
  }

  // ==================== PA CHIME + WEB SPEECH TTS ====================
  function playTerminalChime() {
    if (state.muted || !state.userHasInteracted) return;
    try {
      const AudioCtx = window.AudioContext || window.webkitAudioContext;
      if (!AudioCtx) return;
      const ctx = new AudioCtx();
      const notes = [
        { freq: 659.25, start: 0.0, dur: 0.45 },
        { freq: 523.25, start: 0.22, dur: 0.45 },
        { freq: 783.99, start: 0.46, dur: 0.85 }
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
        gain.gain.exponentialRampToValueAtTime(0.12, ctx.currentTime + n.start + 0.02);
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
      // ignore autoplay blocks
    }
  }

  function speakPa(text) {
    if (state.muted || !state.paVoiceEnabled || !state.userHasInteracted) return;
    if (!('speechSynthesis' in window)) return;
    try {
      window.speechSynthesis.cancel();
      const utter = new SpeechSynthesisUtterance(text);
      utter.rate = 0.96;
      utter.pitch = 0.94;
      utter.volume = 0.9;
      setTimeout(() => {
        if (!state.muted && state.paVoiceEnabled) {
          window.speechSynthesis.speak(utter);
        }
      }, 480);
    } catch (_e) {
      // ignore speech synthesis restrictions
    }
  }

  function showPaBanner(text) {
    const banner = document.getElementById('paToastBanner');
    const label = document.getElementById('paToastText');
    if (!banner || !label) return;
    label.textContent = text;
    banner.classList.remove('opacity-0', '-translate-y-2');
    banner.classList.add('opacity-100', 'translate-y-0');
    clearTimeout(paBannerTimeout);
    paBannerTimeout = setTimeout(hidePaBanner, 11000);
  }

  function hidePaBanner() {
    const banner = document.getElementById('paToastBanner');
    if (!banner) return;
    banner.classList.add('opacity-0', '-translate-y-2');
    banner.classList.remove('opacity-100', 'translate-y-0');
  }

  function setPaLoadingUI(loading) {
    state.paInFlight = loading;
    engineStats.paInFlight = loading;
    const quickBtn = document.getElementById('btnQuickPa');
    const quickIcon = document.getElementById('quickPaIcon');
    const drawerBtn = document.getElementById('btnDrawerPa');
    if (quickBtn) quickBtn.disabled = loading;
    if (quickIcon) quickIcon.textContent = loading ? '⏳' : '🔔';
    if (drawerBtn) {
      drawerBtn.disabled = loading;
      drawerBtn.textContent = loading ? '✈️ Flight deck keying mic...' : '🔔 Ding & Announce';
    }
  }

  function setPaSourceBadge(source) {
    const badge = document.getElementById('paSourceBadge');
    if (!badge) return;
    if (source === 'workers-ai') {
      badge.textContent = '⚡ LIVE AI';
      badge.className = 'px-1.5 py-0.5 rounded text-[9px] font-board bg-emerald-500/15 border border-emerald-400/35 text-emerald-300 truncate';
    } else {
      badge.textContent = '📻 BACKUP PA';
      badge.className = 'px-1.5 py-0.5 rounded text-[9px] font-board bg-amber-500/15 border border-amber-400/35 text-amber-200 truncate';
    }
  }

  function buildPilotFallbackPa(frame) {
    const cs = state.callsign || (TRIP ? TRIP.flight : 'this flight');
    const orig = TRIP ? TRIP.origin.iata : 'origin';
    const dest = TRIP ? TRIP.destination.iata : 'destination';
    const alt = frame ? Math.round(frame.altFt || 0) : 0;
    const gs = frame ? Math.round(frame.gsMph || 0) : 0;
    const rem = frame ? Math.round(frame.distRemMi || 0) : 0;
    const isLandedLive = Boolean(frame && frame.useLive && alt <= 150 && rem <= 15);
    const isGroundOrigin = Boolean(frame && frame.useLive && alt <= 150 && rem > 15);
    const phase = isLandedLive ? 'landed' : (isGroundOrigin ? 'boarding' : (frame ? frame.phaseKey : 'cruise'));
    const wx = state.wxDestSummary ? ` Looks like ${state.wxDestSummary} waiting for us in ${dest}.` : '';

    if (phase === 'preflight' || phase === 'boarding' || phase === 'inbound') {
      return `Folks, flight deck here on ${cs}—cockpit ACARS just sneezed on us so I'm winging this off the backup steam gauges. We're getting set up at ${orig} for the run over to ${dest}, so grab your pre-departure beverage and settle in.${wx}`;
    }
    if (phase === 'landed') {
      return `Folks, captain here—cockpit AI radio took a quick coffee break, so you've got me on the backup mic. Welcome to ${dest} on ${cs}, we're rolling in toward the gate, hope the sky drinks treated you right, and watch your step heading out the jetbridge.${wx}`;
    }
    const rawEta = frame && frame.hudEta ? frame.hudEta.replace(/^ETA\s*/i, '').trim() : '';
    const etaBit = rawEta && !/destination|landed|arrived/i.test(rawEta) ? `, looking at ${rawEta} left` : '';
    const remBit = rem === 1 ? '1 mile' : `${rem.toLocaleString('en-US')} miles`;
    const lm = frame && frame.nextLandmark ? frame.nextLandmark : null;
    const lmSideRaw = lm && lm.side ? lm.side.toLowerCase() : '';
    const sidePhrase = lmSideRaw.includes('both')
      ? 'either window'
      : `the ${lmSideRaw.replace(/\s*seat/g, '').trim() || 'window'} side`;
    const sight = lm
      ? ` If you peek out ${sidePhrase} you'll catch ${lm.name} about ${Math.round(lm.distMi)} miles out.`
      : '';
    return `Folks, flight deck here—cockpit AI intercom just hit a little static so I'm reading straight off the backup gauges. We're cruising at ${alt.toLocaleString('en-US')} feet doing ${gs} miles an hour with ${remBit} to go into ${dest}${etaBit}.${sight}${wx}`;
  }

  function announcePa(message, opts = {}) {
    if (!message) return;
    const ticker = document.getElementById('paTickerText');
    if (ticker) ticker.textContent = message;
    engineStats.paHistory.push({ ts: Date.now(), source: opts.source || 'live', text: message });
    if (engineStats.paHistory.length > 20) engineStats.paHistory.shift();
    if (opts.banner !== false) showPaBanner(message);
    if (opts.chime !== false) playTerminalChime();
    if (opts.speak) speakPa(message);
  }

  async function requestLivePilotPa(triggerReason = 'manual_button', opts = {}) {
    const manual = Boolean(opts.manual);
    if (!TRIP || !state.lastFrame) return;
    if (state.paInFlight) return;
    const now = Date.now();
    if (!manual) {
      if (state.isScrubbing || state.isPlayingSim) return;
      if (now - state.lastAutoPaMs < 120000) return;
      state.lastAutoPaMs = now;
    }

    const f = state.lastFrame;
    const altFtNow = Math.round(f.altFt || 0);
    const remMiNow = Math.round(f.distRemMi || 0);
    const landedOnLive = Boolean(f.useLive && altFtNow <= 150 && remMiNow <= 15);
    const groundOriginLive = Boolean(f.useLive && altFtNow <= 150 && remMiNow > 15);
    const effectivePhaseKey = landedOnLive ? 'landed' : (groundOriginLive ? 'boarding' : f.phaseKey);
    const effectivePhaseLabel = landedOnLive
      ? `On Ground at ${TRIP.destination.iata} — Taxiing to Gate`
      : (groundOriginLive ? `On Ground at ${TRIP.origin.iata} — Pre-Takeoff` : f.phaseLabel);
    const payload = {
      flight: state.callsign,
      from: TRIP.origin.iata,
      fromName: TRIP.origin.city || TRIP.origin.name,
      to: TRIP.destination.iata,
      toName: TRIP.destination.city || TRIP.destination.name,
      aircraft: (f.liveType || TRIP.aircraft) + (f.liveReg ? ` (${f.liveReg})` : ''),
      phaseKey: effectivePhaseKey,
      phaseLabel: effectivePhaseLabel,
      altFt: altFtNow,
      gsMph: Math.round(f.gsMph || 0),
      hdgDeg: Math.round(f.hdg || 0),
      distRemMi: remMiNow,
      etaText: f.hudEta,
      region: f.regionText,
      drinkStatus: f.drinkStatus,
      nextLandmark: f.nextLandmark ? f.nextLandmark.name : '',
      nextLandmarkSide: f.nextLandmark ? f.nextLandmark.side : '',
      nextLandmarkDistMi: f.nextLandmark ? Math.round(f.nextLandmark.distMi) : null,
      destWx: state.wxDestSummary || '',
      trigger: triggerReason,
      isLive: Boolean(f.useLive),
      variation: ++state.paVariation
    };

    setPaLoadingUI(true);
    const ac = new AbortController();
    const timer = setTimeout(() => ac.abort(), 8500);
    try {
      const res = await fetch('/api/pa', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(payload),
        signal: ac.signal
      });
      const data = await res.json().catch(() => ({}));
      if (res.ok && data && data.ok && data.text) {
        engineStats.lastPaSource = 'workers-ai';
        engineStats.lastPaModel = data.model || 'workers-ai';
        engineStats.lastPaError = null;
        setPaSourceBadge('workers-ai');
        announcePa(data.text, {
          chime: true,
          speak: state.paVoiceEnabled,
          banner: true,
          source: 'workers-ai'
        });
        return;
      }
      throw new Error(data.reason || data.error || `HTTP ${res.status}`);
    } catch (err) {
      const errMsg = err && err.name === 'AbortError'
        ? 'timeout'
        : String(err && err.message ? err.message : 'intercom_error').slice(0, 80);
      engineStats.lastPaSource = 'fallback';
      engineStats.lastPaModel = null;
      engineStats.lastPaError = errMsg;
      setPaSourceBadge('fallback');
      const fallbackText = buildPilotFallbackPa(f);
      announcePa(fallbackText, {
        chime: true,
        speak: state.paVoiceEnabled,
        banner: true,
        source: 'fallback'
      });
      showToast(`✈️ Cockpit AI hiccup — backup PA active (${errMsg})`);
    } finally {
      clearTimeout(timer);
      setPaLoadingUI(false);
    }
  }

  function triggerPaAnnouncement() {
    state.userHasInteracted = true;
    requestLivePilotPa('manual_button', { manual: true });
  }

  // ==================== CABIN SHOUTBOX (NO CREDENTIALS) ====================
  function getActiveChatRoom() {
    const raw = (state.callsign || (TRIP ? TRIP.flight : 'UAL1017') || 'UAL1017')
      .toUpperCase()
      .replace(/[^A-Z0-9]/g, '')
      .slice(0, 10);
    return raw.length >= 2 ? raw : 'UAL1017';
  }

  function setChatUnread(unread) {
    const dot = document.getElementById('chatUnreadDot');
    if (dot) dot.classList.toggle('hidden', !unread);
  }

  function setChatSyncLabel(text, ok = true) {
    const el = document.getElementById('chatSyncStatus');
    if (!el) return;
    el.textContent = text;
    el.className = ok ? 'text-[10px] font-board text-emerald-400' : 'text-[10px] font-board text-amber-300';
  }

  function syncChatNickUI() {
    const nickRow = document.getElementById('chatNickRow');
    const chipRow = document.getElementById('chatNickChipRow');
    const label = document.getElementById('chatNickLabel');
    const input = document.getElementById('chatNickInput');
    if (!nickRow || !chipRow) return;
    if (state.chatNick) {
      nickRow.classList.add('hidden');
      chipRow.classList.remove('hidden');
      if (label) label.textContent = state.chatNick;
    } else {
      nickRow.classList.remove('hidden');
      chipRow.classList.add('hidden');
      if (input) input.value = '';
    }
  }

  function setChatNick(raw) {
    const clean = String(raw || '').replace(/[\x00-\x1f\x7f]+/g, ' ').replace(/\s+/g, ' ').trim().slice(0, 20);
    if (!clean) return false;
    state.chatNick = clean;
    try { localStorage.setItem('skydrinking_nick', clean); } catch (_e) { /* ignore private mode */ }
    syncChatNickUI();
    return true;
  }

  function saveChatNickFromInput() {
    const input = document.getElementById('chatNickInput');
    if (!input) return;
    if (setChatNick(input.value)) {
      const msgEl = document.getElementById('chatTextInput');
      if (msgEl) msgEl.focus();
    } else {
      showToast('Pick a nickname (1–20 chars)');
    }
  }

  function editChatNick() {
    const nickRow = document.getElementById('chatNickRow');
    const chipRow = document.getElementById('chatNickChipRow');
    const input = document.getElementById('chatNickInput');
    if (nickRow) nickRow.classList.remove('hidden');
    if (chipRow) chipRow.classList.add('hidden');
    if (input) {
      input.value = state.chatNick || '';
      input.focus();
      input.select();
    }
  }

  function formatChatTime(tsMs) {
    try {
      return new Date(tsMs).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });
    } catch (_e) {
      return '';
    }
  }

  function renderChatMessages(autoScroll = false) {
    const box = document.getElementById('chatMessages');
    if (!box) return;
    const wasNearBottom = autoScroll || (box.scrollHeight - box.scrollTop - box.clientHeight < 48);
    box.textContent = '';

    if (!state.chatMessages.length) {
      const empty = document.createElement('div');
      empty.className = 'text-[11px] text-slate-500 text-center py-8 px-2';
      empty.textContent = `Quiet cabin on ${getActiveChatRoom()}. Pick a nickname and say hi!`;
      box.appendChild(empty);
      return;
    }

    const myNickLower = (state.chatNick || '').toLowerCase();
    state.chatMessages.forEach((m) => {
      const isMe = myNickLower && String(m.nick || '').toLowerCase() === myNickLower;
      const row = document.createElement('div');
      row.className = isMe
        ? 'rounded-lg px-2.5 py-1.5 bg-white/[0.06] border border-white/10'
        : 'rounded-lg px-2.5 py-1.5 bg-radar-panel/80 border border-radar-border';

      const meta = document.createElement('div');
      meta.className = 'flex items-baseline justify-between gap-2 mb-0.5';

      const nickEl = document.createElement('span');
      nickEl.className = isMe ? 'text-[11px] font-bold theme-text truncate' : 'text-[11px] font-bold text-slate-200 truncate';
      nickEl.textContent = String(m.nick || 'anon');

      const timeEl = document.createElement('span');
      timeEl.className = 'text-[9px] font-board text-slate-500 shrink-0 tabular';
      timeEl.textContent = formatChatTime(m.ts);

      meta.appendChild(nickEl);
      meta.appendChild(timeEl);

      const body = document.createElement('div');
      body.className = 'text-xs text-slate-200 leading-snug break-words';
      body.textContent = String(m.text || '');

      row.appendChild(meta);
      row.appendChild(body);
      box.appendChild(row);
    });

    if (wasNearBottom) {
      box.scrollTop = box.scrollHeight;
    }
  }

  function resetChatForRoom() {
    const room = getActiveChatRoom();
    engineStats.chatRoom = room;
    const badge = document.getElementById('chatRoomBadge');
    if (badge) badge.textContent = room;
    if (state.chatLoadedRoom !== room) {
      state.chatMessages = [];
      state.chatLastId = 0;
      state.chatLoadedRoom = '';
      setChatUnread(false);
      renderChatMessages(true);
    }
  }

  async function pollChatMessages(forceFull = false) {
    if (state.chatPolling) return;
    const room = getActiveChatRoom();
    engineStats.chatRoom = room;
    const badge = document.getElementById('chatRoomBadge');
    if (badge) badge.textContent = room;

    const fullLoad = forceFull || state.chatLoadedRoom !== room;
    const after = fullLoad ? 0 : state.chatLastId;

    state.chatPolling = true;
    try {
      const res = await fetch(`/api/chat?room=${encodeURIComponent(room)}&limit=60&after=${after}`, {
        headers: { Accept: 'application/json' }
      });
      const data = await res.json().catch(() => ({}));
      if (!res.ok || !data.ok) throw new Error(data.error || `HTTP ${res.status}`);

      const incoming = Array.isArray(data.messages) ? data.messages : [];
      if (fullLoad) {
        state.chatMessages = incoming.slice(-80);
        state.chatLastId = state.chatMessages.length ? state.chatMessages[state.chatMessages.length - 1].id : 0;
        state.chatLoadedRoom = room;
        renderChatMessages(true);
      } else if (incoming.length) {
        const seen = new Set(state.chatMessages.map((m) => m.id));
        let added = 0;
        incoming.forEach((m) => {
          if (!seen.has(m.id)) {
            state.chatMessages.push(m);
            added += 1;
          }
        });
        if (state.chatMessages.length > 80) state.chatMessages = state.chatMessages.slice(-80);
        if (state.chatMessages.length) state.chatLastId = state.chatMessages[state.chatMessages.length - 1].id;
        if (added > 0) {
          renderChatMessages(false);
          if (state.openDrawer !== 'chat') setChatUnread(true);
        }
      }
      engineStats.chatCount = state.chatMessages.length;
      engineStats.chatStatus = 'live';
      setChatSyncLabel('Live', true);
    } catch (_err) {
      engineStats.chatStatus = 'offline';
      setChatSyncLabel('Offline', false);
    } finally {
      state.chatPolling = false;
    }
  }

  async function handleChatSubmit(event) {
    event.preventDefault();
    state.userHasInteracted = true;

    const nickInput = document.getElementById('chatNickInput');
    const nickRow = document.getElementById('chatNickRow');
    if ((!state.chatNick || (nickRow && !nickRow.classList.contains('hidden'))) && nickInput && nickInput.value.trim()) {
      setChatNick(nickInput.value);
    }
    if (!state.chatNick) {
      showToast('Pick a nickname first!');
      if (nickInput) nickInput.focus();
      return;
    }

    const textInput = document.getElementById('chatTextInput');
    const sendBtn = document.getElementById('chatSendBtn');
    const text = (textInput ? textInput.value : '').replace(/[\x00-\x1f\x7f]+/g, ' ').trim();
    if (!text) return;

    const room = getActiveChatRoom();
    if (sendBtn) sendBtn.disabled = true;
    try {
      const res = await fetch('/api/chat', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ room, nick: state.chatNick, text })
      });
      const data = await res.json().catch(() => ({}));
      if (!res.ok || !data.ok || !data.message) {
        throw new Error(data.error || `HTTP ${res.status}`);
      }
      if (!state.chatMessages.some((m) => m.id === data.message.id)) {
        state.chatMessages.push(data.message);
        if (state.chatMessages.length > 80) state.chatMessages = state.chatMessages.slice(-80);
      }
      state.chatLastId = Math.max(state.chatLastId, data.message.id);
      state.chatLoadedRoom = room;
      engineStats.chatCount = state.chatMessages.length;
      engineStats.chatStatus = 'live';
      setChatSyncLabel('Live', true);
      if (textInput) textInput.value = '';
      renderChatMessages(true);
      if (textInput) textInput.focus();
    } catch (err) {
      showToast(`Shoutbox: ${err.message || 'Could not send'}`);
    } finally {
      if (sendBtn) sendBtn.disabled = false;
    }
  }

  function togglePaVoice(enabled) {
    state.paVoiceEnabled = Boolean(enabled);
    showToast(state.paVoiceEnabled ? 'PA Voice (TTS) enabled' : 'PA Voice (TTS) off');
  }

  function toggleMuteAudio() {
    state.muted = !state.muted;
    const btn = document.getElementById('btnMuteAudio');
    if (btn) btn.textContent = state.muted ? '🔇 MUTE' : '🔊 ON';
    if (state.muted && 'speechSynthesis' in window) window.speechSynthesis.cancel();
    showToast(state.muted ? 'Audio muted' : 'Audio enabled');
  }

  function showToast(msg) {
    const box = document.getElementById('toastBox');
    document.getElementById('toastMessage').textContent = msg;
    box.classList.remove('opacity-0', 'translate-y-2');
    box.classList.add('opacity-100', 'translate-y-0');
    clearTimeout(toastTimeout);
    toastTimeout = setTimeout(() => {
      box.classList.add('opacity-0', 'translate-y-2');
      box.classList.remove('opacity-100', 'translate-y-0');
    }, 2600);
  }

  // ==================== MAP & VECTOR LAYERS ====================
  function buildVectorBasemap() {
    vectorBaseGroup = L.layerGroup();
    for (let lat = 25; lat <= 50; lat += 5) {
      L.polyline([[lat, -130], [lat, -65]], {
        color: 'rgba(255,255,255,0.05)', weight: 0.7, dashArray: '3 6', interactive: false
      }).addTo(vectorBaseGroup);
    }
    for (let lon = -125; lon <= -65; lon += 5) {
      L.polyline([[22, lon], [52, lon]], {
        color: 'rgba(255,255,255,0.05)', weight: 0.7, dashArray: '3 6', interactive: false
      }).addTo(vectorBaseGroup);
    }
    vectorCoastPoly = L.polygon(BOOT.usCoastlinePoly, {
      color: 'rgba(255,255,255,0.18)',
      weight: 1.2,
      fillColor: '#111724',
      fillOpacity: 0.94,
      interactive: false
    }).addTo(vectorBaseGroup);

    BOOT.usWaterPolys.forEach((coords) => {
      L.polygon(coords, {
        color: 'rgba(255,255,255,0.08)', weight: 0.8, fillColor: '#0b0e14', fillOpacity: 0.96, interactive: false
      }).addTo(vectorBaseGroup);
    });
    L.polyline(BOOT.usStateBorders, {
      color: 'rgba(255,255,255,0.09)', weight: 0.9, interactive: false
    }).addTo(vectorBaseGroup);

    BOOT.usStateLabels.forEach((lbl) => {
      L.marker([lbl.lat, lbl.lon], {
        interactive: false,
        icon: L.divIcon({ className: 'atc-state-label', html: lbl.code, iconSize: [20, 12], iconAnchor: [10, 6] })
      }).addTo(vectorBaseGroup);
    });
    BOOT.usAviationHubs.forEach((hub) => {
      L.circleMarker([hub.lat, hub.lon], {
        radius: 1.8, color: '#475569', fillColor: '#64748b', fillOpacity: 0.75, weight: 1, interactive: false
      }).addTo(vectorBaseGroup);
      L.marker([hub.lat, hub.lon], {
        interactive: false,
        icon: L.divIcon({ className: 'atc-hub-label', html: `<span style="margin-left:5px;">${hub.code}</span>`, iconSize: [28, 10], iconAnchor: [0, 5] })
      }).addTo(vectorBaseGroup);
    });
    return vectorBaseGroup;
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
            <svg width="28" height="28" viewBox="0 0 24 24" fill="${color}" stroke="#0b0e14" stroke-width="0.7">
              <path d="M12 2c.7 0 1.3.7 1.4 1.6l.3 5.2 7.3 4.2v2l-7.3-2.2-.2 4.7 2.5 1.8V21l-4-1.2L8 21v-1.7l2.5-1.8-.2-4.7L3 15v-2l7.3-4.2.3-5.2C10.7 2.7 11.3 2 12 2z"/>
            </svg>
          </div>
          <div class="absolute left-9 top-1/2 -translate-y-1/2 whitespace-nowrap px-2 py-0.5 rounded-md bg-[#111622]/94 border text-[10px] font-mono font-bold text-white shadow-lg pointer-events-none"
               style="border-color: ${color}88;">
            ${labelText}
          </div>
        </div>
      `,
      iconSize: [36, 36],
      iconAnchor: [18, 18]
    });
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
    }).addTo(airportGroup);

    const icon = L.divIcon({
      className: '',
      html: `
        <div class="flex items-center gap-1 -translate-x-1/2 -translate-y-1/2">
          <div class="w-3 h-3 rounded-full border-2 border-white shadow" style="background:${color}; box-shadow: 0 0 10px ${color};"></div>
          <span class="px-1.5 py-0.5 rounded bg-[#111622]/92 border border-white/15 font-mono text-[10px] font-bold text-white">${ap.iata}</span>
        </div>
      `,
      iconSize: [0, 0]
    });

    L.marker([ap.lat, ap.lon], { icon })
      .bindPopup(`
        <div class="text-xs space-y-1 min-w-[165px]">
          <div class="font-mono font-bold text-sm" style="color:${color}">${ap.icao} (${ap.iata})</div>
          <div class="text-slate-200 font-medium">${ap.name}</div>
          <div class="text-slate-400 font-mono text-[11px]">${ap.gate}</div>
          <div class="text-slate-500 font-mono text-[10px]">Elev: ${Math.round(ap.elevFt).toLocaleString()} ft</div>
        </div>
      `)
      .addTo(airportGroup);
  }

  function initMap() {
    map = L.map('map', {
      zoomControl: true,
      preferCanvas: true,
      worldCopyJump: true
    }).setView([36.3, -95.2], 5);

    buildVectorBasemap().addTo(map);
    nexradLayer = L.tileLayer('https://mesonet.agron.iastate.edu/cache/tile.py/1.0.0/nexrad-n0q-900913/{z}/{x}/{y}.png', {
      opacity: 0.36,
      attribution: 'Built-In ATC Vector (Rust/WASM) • NEXRAD &copy; IEM/NOAA',
      maxZoom: 14
    }).addTo(map);

    routePlannedLine = L.polyline([], {
      color: THEMES[state.themeKey].accent,
      weight: 2.2,
      dashArray: '6 8',
      opacity: 0.65
    }).addTo(map);

    routeFlownLine = L.polyline([], {
      color: THEMES[state.themeKey].accent2,
      weight: 3.2,
      opacity: 0.95
    }).addTo(map);

    airportGroup = L.layerGroup().addTo(map);
    waypointGroup = L.layerGroup().addTo(map);
    landmarkGroup = L.layerGroup().addTo(map);
    trafficGroup = L.layerGroup().addTo(map);

    planeMarker = L.marker(state.planeLatLng, {
      icon: createPlaneIcon(72, state.callsign, 'schedule'),
      zIndexOffset: 1000
    }).addTo(map);

    map.on('dragstart', () => {
      if (state.followPlane) {
        state.followPlane = false;
        updateFollowButtonUI();
      }
      if (!isFinePointer) setMastheadCompact(true);
    });
    map.on('click', () => {
      state.userHasInteracted = true;
      closeAllDrawers();
      if (!isFinePointer) setMastheadCompact(true);
    });

    // Device-split masthead shrink trigger
    const mapEl = document.getElementById('map');
    if (isFinePointer) {
      mapEl.addEventListener('pointerenter', () => setMastheadCompact(true));
    } else {
      mapEl.addEventListener('touchstart', () => setMastheadCompact(true), { passive: true });
    }
  }

  function renderTripLayers() {
    if (!map || !TRIP) return;
    airportGroup.clearLayers();
    waypointGroup.clearLayers();

    const fullCoords = TRIP.waypoints.map((w) => [w.lat, w.lon]);
    routePlannedLine.setLatLngs(fullCoords);
    routePlannedLine.setStyle({ color: THEMES[state.themeKey].accent });
    routeFlownLine.setStyle({ color: THEMES[state.themeKey].accent2 });

    addAirportMarker(TRIP.origin, '#38bdf8');
    addAirportMarker(TRIP.destination, '#34d399');

    TRIP.waypoints.slice(1, -1).forEach((wp) => {
      L.circleMarker([wp.lat, wp.lon], {
        radius: 3,
        color: '#94a3b8',
        weight: 1.2,
        fillColor: '#0b0e14',
        fillOpacity: 1
      })
        .bindTooltip(`${wp.id} • ${wp.region}`, { direction: 'top', offset: [0, -6], className: 'wp-tooltip' })
        .addTo(waypointGroup);
    });

    renderLandmarkPins();
    setTimeout(() => {
      map.invalidateSize();
      if (fullCoords.length >= 2) {
        map.fitBounds(routePlannedLine.getBounds(), { padding: [46, 46] });
      }
    }, 120);
  }

  function renderLandmarkPins() {
    if (!landmarkGroup || !TRIP) return;
    landmarkGroup.clearLayers();
    const theme = THEMES[state.themeKey];

    TRIP.landmarks.forEach((lm) => {
      const pinIcon = L.divIcon({
        className: '',
        html: `
          <div class="w-6 h-6 -translate-x-1/2 -translate-y-1/2 rounded-full bg-[#111622]/92 border flex items-center justify-center text-xs shadow hover:scale-125 transition-transform cursor-pointer"
               style="border-color: ${theme.accentBorder || theme.border};">
            ${lm.emoji}
          </div>
        `,
        iconSize: [0, 0]
      });

      L.marker([lm.lat, lm.lon], { icon: pinIcon })
        .bindTooltip(`${lm.emoji} ${lm.name}`, { direction: 'top', offset: [0, -12], className: 'wp-tooltip' })
        .bindPopup(`
          <div class="text-xs space-y-1.5 max-w-[210px]">
            <div class="font-bold text-white">${lm.emoji} ${lm.name}</div>
            <div class="inline-block px-1.5 py-0.5 rounded text-[9px] font-board font-bold" style="background:${theme.soft}; color:${theme.accent}; border:1px solid ${theme.border};">${lm.side}</div>
            <p class="text-slate-300 leading-relaxed text-[11px]">${lm.vibe}</p>
          </div>
        `)
        .addTo(landmarkGroup);
    });

    const el = document.getElementById('landmarksList');
    if (el) {
      el.innerHTML = TRIP.landmarks.map((lm) => `
        <button type="button" onclick="zoomToLandmark('${lm.id}')"
          class="w-full text-left flex items-start gap-2 px-2.5 py-2 rounded-lg cmd-btn">
          <span class="text-base leading-none mt-0.5">${lm.emoji}</span>
          <div class="min-w-0 flex-1">
            <div class="flex items-center justify-between gap-1.5">
              <span class="text-xs font-semibold text-slate-100 truncate">${lm.name}</span>
              <span class="text-[9px] font-board text-slate-400 shrink-0">${lm.side}</span>
            </div>
            <div class="text-[11px] text-slate-400 line-clamp-1 mt-0.5">${lm.vibe}</div>
          </div>
        </button>
      `).join('');
    }
    const cnt = document.getElementById('landmarksCountBadge');
    if (cnt) cnt.textContent = `${TRIP.landmarks.length} Stop${TRIP.landmarks.length === 1 ? '' : 's'}`;
  }

  function formatShortTime(ms, tz) {
    try {
      return new Date(ms).toLocaleTimeString('en-US', { timeZone: tz, hour: '2-digit', minute: '2-digit' });
    } catch (_e) {
      return '--:--';
    }
  }

  function hydrateTripUI() {
    if (!TRIP) return;
    const orig = TRIP.origin;
    const dest = TRIP.destination;
    const fl = Math.round(TRIP.cruiseAltFt / 100);

    document.getElementById('headerFlightTitle').textContent = state.callsign;
    document.getElementById('headerRouteSummary').textContent = `${orig.iata} ▸ ${dest.iata}`;
    document.getElementById('btnCamOrig').textContent = orig.iata;
    document.getElementById('btnCamDest').textContent = dest.iata;
    document.getElementById('scrubOrigIata').textContent = orig.iata;
    document.getElementById('scrubDestIata').textContent = dest.iata;
    document.getElementById('clockOrigLabel').textContent = orig.iata;
    document.getElementById('clockDestLabel').textContent = dest.iata;

    document.getElementById('profTitle').textContent = `Vertical Profile (FL${fl})`;
    document.getElementById('profTopLabel').textContent = `${Math.round(TRIP.cruiseAltFt).toLocaleString()} FT`;
    document.getElementById('profOrigLabel').textContent = `${orig.iata} (${Math.round(orig.elevFt).toLocaleString()} FT)`;
    document.getElementById('profMidLabel').textContent = `FL${fl}`;
    document.getElementById('profDestLabel').textContent = `${dest.iata} (${Math.round(dest.elevFt).toLocaleString()} FT)`;

    document.getElementById('bpOrigIata').textContent = orig.iata;
    document.getElementById('bpOrigGate').textContent = orig.gate.replace(/^.*Gate\s+/i, '').trim() || orig.gate;
    document.getElementById('bpOrigName').textContent = orig.name;
    document.getElementById('bpOrigTime').textContent = `DEP ${formatShortTime(TRIP.schedule.takeoffMs, orig.tz)}`;

    document.getElementById('bpDestIata').textContent = dest.iata;
    document.getElementById('bpDestGate').textContent = dest.gate.replace(/^.*Gate\s+/i, '').trim() || dest.gate;
    document.getElementById('bpDestName').textContent = dest.name;
    document.getElementById('bpDestTime').textContent = `ARR ${formatShortTime(TRIP.schedule.landingMs, dest.tz)}`;

    const blockMin = Math.max(0, Math.round((TRIP.schedule.gateArrMs - TRIP.schedule.gateDepMs) / 60000));
    document.getElementById('bpBlockText').textContent = `${Math.floor(blockMin / 60)}H ${blockMin % 60}M`;
    document.getElementById('bpRouteString').textContent = TRIP.routeString;
    document.getElementById('bpStampRoute').textContent = `${state.callsign} // ${orig.iata}-${dest.iata}`;

    document.getElementById('wxOrigIcao').textContent = orig.icao;
    document.getElementById('wxOrigName').textContent = `${orig.name} • ${Math.round(orig.elevFt).toLocaleString()} ft`;
    document.getElementById('wxOrigAtc').href = `https://www.liveatc.net/search/?icao=${encodeURIComponent(orig.icao)}`;
    document.getElementById('wxDestIcao').textContent = dest.icao;
    document.getElementById('wxDestName').textContent = `${dest.name} • ${Math.round(dest.elevFt).toLocaleString()} ft`;
    document.getElementById('wxDestAtc').href = `https://www.liveatc.net/search/?icao=${encodeURIComponent(dest.icao)}`;

    // Populate Trip Form defaults
    document.getElementById('tripFlight').value = TRIP.flight;
    document.getElementById('tripFrom').value = orig.iata;
    document.getElementById('tripTo').value = dest.iata;

    // Preset leg buttons
    const presetRow = document.getElementById('presetLegRow');
    if (presetRow) {
      presetRow.classList.toggle('hidden', !TRIP.inboundFlight);
      if (TRIP.inboundFlight) {
        document.getElementById('btnModeOutbound').textContent = `DEP: ${TRIP.flight}`;
        document.getElementById('btnModeInbound').textContent = `ARR: ${TRIP.inboundFlight}`;
      }
    }

    updateExternalLinksForCallsign(state.callsign);
    engineStats.trip = { flight: TRIP.flight, from: orig.iata, to: dest.iata, totalMiles: TRIP.totalMiles, isDefault: TRIP.isDefault };
  }

  function updateClocks() {
    if (!TRIP) return;
    document.getElementById('clockOrig').textContent = formatShortTime(Date.now(), TRIP.origin.tz);
    document.getElementById('clockDest').textContent = formatShortTime(Date.now(), TRIP.destination.tz);
    try {
      document.getElementById('clockUtc').textContent = new Date().toLocaleTimeString('en-GB', {
        timeZone: 'UTC', hour: '2-digit', minute: '2-digit'
      }) + 'Z';
    } catch (_e) { /* noop */ }
  }

  function setFeedBadge(mode, text) {
    const badge = document.getElementById('feedStatusBadge');
    const dot = document.getElementById('feedStatusDot');
    const label = document.getElementById('feedStatusText');
    if (label) label.textContent = text;
    if (mode === 'live') {
      badge.className = 'inline-flex items-center gap-1 px-1.5 py-0.5 rounded-full text-[9px] font-board uppercase tracking-wider bg-emerald-500/15 border border-emerald-400/35 text-emerald-300 shrink-0';
      dot.className = 'w-1.5 h-1.5 rounded-full bg-emerald-400 animate-pulse';
    } else if (mode === 'inbound' || mode === 'preview') {
      badge.className = 'inline-flex items-center gap-1 px-1.5 py-0.5 rounded-full text-[9px] font-board uppercase tracking-wider bg-amber-500/15 border border-amber-400/35 text-amber-300 shrink-0';
      dot.className = 'w-1.5 h-1.5 rounded-full bg-amber-400';
    } else {
      badge.className = 'inline-flex items-center gap-1 px-1.5 py-0.5 rounded-full text-[9px] font-board uppercase tracking-wider bg-white/5 border border-radar-border text-slate-300 shrink-0';
      dot.className = 'w-1.5 h-1.5 rounded-full bg-cyan-400';
    }
  }

  function updateWasmBadges() {
    const el = document.getElementById('valWasmEngine');
    if (el) el.textContent = `🦀 v${BOOT.engine.version} • ${engineStats.lastFrameMs.toFixed(2)} ms`;
    const badge = document.getElementById('wasmStatusBadge');
    if (badge) {
      const kb = (engineStats.wasmBytes / 1024).toFixed(0);
      badge.title = `${BOOT.engine.name} v${BOOT.engine.version} (${kb} KiB .wasm) • ${BOOT.engine.airportCount} airports • ${engineStats.totalFrames} ticks`;
    }
  }

  function updateFlightDisplay() {
    if (!wasmExports || !planeMarker || !TRIP) return;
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

    const svg = frame.verticalSvg;
    document.getElementById('profLine').setAttribute('d', svg.dLine);
    document.getElementById('profArea').setAttribute('d', svg.dArea);
    document.getElementById('profFlownLine').setAttribute('d', svg.dFlown);
    document.getElementById('profPlaneDot').setAttribute('cx', svg.dotX.toFixed(1));
    document.getElementById('profPlaneDot').setAttribute('cy', svg.dotY.toFixed(1));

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

    const equip = frame.liveType || TRIP.aircraft;
    document.getElementById('valEquipment').textContent = frame.liveReg ? `${equip} • ${frame.liveReg}` : equip;
    document.getElementById('sheetSummaryText').textContent = `${state.callsign} • ${frame.altDisplay} • ${frame.speedDisplay}`;

    document.getElementById('drinkStatusBadge').textContent = frame.drinkStatus;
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
          ? 'bg-sky-400 border-sky-300 ring-4 ring-sky-500/20'
          : 'bg-radar-bg border-slate-600';
      const titleColor = s.active ? 'text-sky-300 font-semibold' : s.done ? 'text-slate-200' : 'text-slate-400';
      return `
        <li class="ml-4">
          <span class="absolute -left-[5.5px] mt-1 w-2.5 h-2.5 rounded-full border-2 ${dotColor}"></span>
          <div class="text-xs ${titleColor}">${s.title}</div>
          <div class="text-[10px] font-board text-slate-500 mt-0.5">${s.time}</div>
        </li>
      `;
    }).join('');

    state.lastFrame = frame;

    // Chattier live AI Pilot PA auto-triggers (phase change, live lock, 100mi out, approaching landmark)
    if (!state.isScrubbing && !state.isPlayingSim) {
      if (state.lastPhaseKey === null) {
        state.lastPhaseKey = frame.phaseKey;
        state.lastLiveLocked = frame.useLive;
        state.announced100Mi = frame.distRemMi <= 100;
        state.lastAnnouncedLandmarkId = frame.nextLandmark && frame.nextLandmark.distMi <= 45 ? frame.nextLandmark.id : null;
      } else {
        let triggerReason = null;
        if (frame.phaseKey !== state.lastPhaseKey) {
          triggerReason = `phase_change_${frame.phaseKey}`;
        } else if (!state.lastLiveLocked && frame.useLive) {
          triggerReason = 'live_transponder_lock';
        } else if (!state.announced100Mi && frame.distRemMi > 10 && frame.distRemMi <= 100) {
          state.announced100Mi = true;
          triggerReason = '100_miles_out';
        } else if (
          frame.nextLandmark &&
          frame.nextLandmark.distMi <= 45 &&
          frame.nextLandmark.id !== state.lastAnnouncedLandmarkId
        ) {
          state.lastAnnouncedLandmarkId = frame.nextLandmark.id;
          triggerReason = `approaching_${frame.nextLandmark.id}`;
        }

        state.lastPhaseKey = frame.phaseKey;
        state.lastLiveLocked = frame.useLive;
        if (triggerReason) {
          requestLivePilotPa(triggerReason, { manual: false });
        }
      }
    }

    lastShareText = frame.shareStatusText;
    updateWasmBadges();
  }

  // ==================== WEATHER & LIVE ADS-B ====================
  async function fetchNwsWeather(icao, slot) {
    try {
      const res = await fetch(`https://api.weather.gov/stations/${icao}/observations/latest`, {
        headers: { Accept: 'application/geo+json' }
      });
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
      const w = wasmDecodeNws(await res.text());
      if (w.error) throw new Error(w.error);
      document.getElementById(`wx${slot}Temp`).textContent = w.tempDisplay;
      document.getElementById(`wx${slot}Wind`).textContent = w.windDisplay;
      document.getElementById(`wx${slot}Baro`).textContent = w.baroDisplay;
      document.getElementById(`wx${slot}Cond`).textContent = w.condition;
      const catEl = document.getElementById(`wx${slot}Cat`);
      catEl.textContent = w.cat;
      catEl.className = `px-1.5 py-0.5 rounded text-[10px] font-board font-bold border ${w.catClass}`;
      const wxBits = [w.tempDisplay, w.condition, w.windDisplay ? `winds ${w.windDisplay}` : ''].filter((x) => x && x !== 'N/A' && x !== '--°F');
      if (slot === 'Orig') state.wxOrigSummary = wxBits.join(', ');
      if (slot === 'Dest') state.wxDestSummary = wxBits.join(', ');
    } catch (_err) {
      document.getElementById(`wx${slot}Cond`).textContent = 'NWS station unavailable';
    }
  }

  async function pollLiveAdsb() {
    const cs = state.callsign.trim().toUpperCase();
    if (!cs) return;

    const proxyBase = state.proxyUrl
      ? state.proxyUrl.replace(/\/$/, '')
      : (state.useBuiltinProxy ? '/api/adsb' : '');

    if (proxyBase) {
      try {
        const res = await fetch(`${proxyBase}/v2/callsign/${encodeURIComponent(cs)}`);
        if (res.ok) {
          const parsed = wasmParseAdsbLol(await res.text(), state.planeHeading);
          if (parsed && parsed.lat != null && parsed.lon != null) {
            state.liveAdsbData = parsed;
            state.liveSource = 'adsb.lol';
            engineStats.adsbSource = proxyBase === '/api/adsb' ? 'pages-proxy' : 'custom-proxy';
            updateFlightDisplay();
          } else {
            state.liveAdsbData = null;
          }
          await fetchLiveNearbyTraffic(proxyBase, cs);
          return;
        }
      } catch (_err) {
        state.liveAdsbData = null;
      }
    }

    if (state.useOpenSky) {
      try {
        const url = 'https://opensky-network.org/api/states/all?lamin=24.0&lomin=-126.0&lamax=50.0&lomax=-66.0';
        const res = await fetch(url);
        if (res.ok) {
          const parsed = wasmParseOpensky(await res.text(), cs, state.planeHeading);
          if (parsed && parsed.lat != null && parsed.lon != null) {
            state.liveAdsbData = parsed;
            state.liveSource = 'opensky';
            engineStats.adsbSource = 'opensky';
            updateFlightDisplay();
            return;
          }
        }
      } catch (_err) { /* ignore CORS/rate-limit */ }
    }

    state.liveAdsbData = null;
    engineStats.adsbSource = 'ambient-sim';
    renderAmbientTraffic();
  }

  async function fetchLiveNearbyTraffic(proxyBase, targetCallsign) {
    if (!TRIP) return;
    try {
      const [oRes, dRes] = await Promise.all([
        fetch(`${proxyBase}/v2/point/${TRIP.origin.lat}/${TRIP.origin.lon}/30`).then((r) => r.json()),
        fetch(`${proxyBase}/v2/point/${TRIP.destination.lat}/${TRIP.destination.lon}/30`).then((r) => r.json())
      ]);
      const oList = (oRes.ac || []).map((a) => ({ ...a, hub: TRIP.origin.iata }));
      const dList = (dRes.ac || []).map((a) => ({ ...a, hub: TRIP.destination.iata }));
      const combined = [...oList, ...dList].filter(
        (a) => a.lat != null && a.lon != null && (a.flight || '').trim().toUpperCase() !== targetCallsign
      );

      trafficGroup.clearLayers();
      combined.slice(0, 80).forEach((a) => {
        const cs = (a.flight || a.hex || 'UNK').trim();
        const alt = a.alt_baro === 'ground' ? 'GND' : `${Number(a.alt_baro || 0).toLocaleString()} ft`;
        L.circleMarker([a.lat, a.lon], {
          radius: 3.2,
          color: a.hub === TRIP.origin.iata ? '#7dd3fc' : '#6ee7b7',
          fillColor: '#111622',
          fillOpacity: 0.9,
          weight: 1.4
        })
          .bindPopup(`<div class="font-mono text-xs"><strong>${cs}</strong> (${a.t || 'AC'})<br/>Alt: ${alt} • GS: ${a.gs ? Math.round(a.gs) + ' kt' : '--'}</div>`)
          .addTo(trafficGroup);
      });

      const badge = document.getElementById('trafficModeBadge');
      badge.textContent = `LIVE (${combined.length} AC)`;
      badge.className = 'px-1.5 py-0.5 rounded-full text-[9px] font-board bg-emerald-500/15 text-emerald-300 border border-emerald-400/35';
      document.getElementById('trafficSummaryText').textContent = `Live ADS-B within 30 NM of ${TRIP.origin.iata} (${oList.length}) & ${TRIP.destination.iata} (${dList.length}).`;

      document.getElementById('nearbyTrafficList').innerHTML = combined.slice(0, 12).map((a) => `
        <div class="flex items-center justify-between px-2.5 py-1.5 rounded-lg bg-radar-bg border border-radar-border text-[11px] font-board">
          <div><span class="font-bold text-slate-200">${(a.flight || a.hex).trim()}</span> <span class="text-slate-500">${a.t || ''}</span></div>
          <div><span class="${a.hub === TRIP.origin.iata ? 'text-sky-400' : 'text-emerald-400'}">${a.hub}</span> <span class="text-slate-400 ml-1.5">${a.alt_baro === 'ground' ? 'GND' : (a.alt_baro || '?') + 'ft'}</span></div>
        </div>
      `).join('');
    } catch (_e) {
      renderAmbientTraffic();
    }
  }

  function renderAmbientTraffic() {
    if (!trafficGroup || !wasmExports || !TRIP) return;
    state.simTrafficPhase += 0.004;
    const points = wasmStepAmbientTraffic(state.simTrafficPhase);
    trafficGroup.clearLayers();

    points.forEach((t) => {
      const color = t.hub === TRIP.origin.iata ? '#7dd3fc' : '#6ee7b7';
      const miniPlane = L.divIcon({
        className: '',
        html: `<div style="transform: rotate(${t.hdg}deg); opacity: 0.7;"><svg width="13" height="13" viewBox="0 0 24 24" fill="${color}"><path d="M12 2l1.2 6.8 6.8 4v1.8l-6.8-2-.2 4.4 2.2 1.6V20l-3.2-1-3.2 1v-1.4l2.2-1.6-.2-4.4-6.8 2v-1.8l6.8-4z"/></svg></div>`,
        iconSize: [13, 13],
        iconAnchor: [6.5, 6.5]
      });
      L.marker([t.lat, t.lon], { icon: miniPlane })
        .bindPopup(`<div class="font-mono text-xs"><strong>${t.cs}</strong> (${t.type})<br/>${t.status} • ${t.alt.toLocaleString()} ft</div>`)
        .addTo(trafficGroup);
    });

    document.getElementById('nearbyTrafficList').innerHTML = points.map((t) => `
      <div class="flex items-center justify-between px-2.5 py-1.5 rounded-lg bg-radar-bg border border-radar-border text-[11px] font-board">
        <div><span class="font-bold text-slate-200">${t.cs}</span> <span class="text-slate-500">${t.type}</span></div>
        <div><span class="${t.hub === TRIP.origin.iata ? 'text-sky-400' : 'text-emerald-400'}">${t.status}</span> <span class="text-slate-400 ml-1.5">${t.alt.toLocaleString()}ft</span></div>
      </div>
    `).join('');
  }

  // ==================== CAMERA, LAYERS, THEMES, TRIP SWITCHING ====================
  function updateFollowButtonUI() {
    const btn = document.getElementById('btnFollowCam');
    if (!btn) return;
    btn.className = state.followPlane
      ? 'py-1.5 rounded-lg text-[11px] font-semibold border theme-btn-active'
      : 'cmd-btn py-1.5 rounded-lg text-[11px] font-semibold';
  }

  function focusCamera(target) {
    if (!map || !TRIP) return;
    if (target === 'plane') {
      state.followPlane = true;
      map.setView(state.planeLatLng, Math.max(map.getZoom(), 7), { animate: true });
    } else if (target === 'route') {
      state.followPlane = false;
      map.fitBounds(routePlannedLine.getBounds(), { padding: [46, 46], animate: true });
    } else if (target === 'origin' || target === 'phx') {
      state.followPlane = false;
      map.setView([TRIP.origin.lat, TRIP.origin.lon], 10, { animate: true });
    } else if (target === 'dest' || target === 'iad') {
      state.followPlane = false;
      map.setView([TRIP.destination.lat, TRIP.destination.lon], 10, { animate: true });
    }
    updateFollowButtonUI();
  }

  function setLayerButtonStyle(id, active) {
    const btn = document.getElementById(id);
    if (!btn) return;
    btn.className = active
      ? 'py-1.5 px-2.5 rounded-lg text-[11px] font-semibold border theme-btn-active text-left'
      : 'py-1.5 px-2.5 rounded-lg text-[11px] font-semibold cmd-btn text-left opacity-70';
  }

  function toggleWeatherRadar() {
    state.radarVisible = !state.radarVisible;
    if (state.radarVisible) nexradLayer.addTo(map); else map.removeLayer(nexradLayer);
    setLayerButtonStyle('btnToggleRadar', state.radarVisible);
  }
  function toggleWaypoints() {
    state.waypointsVisible = !state.waypointsVisible;
    if (state.waypointsVisible) waypointGroup.addTo(map); else map.removeLayer(waypointGroup);
    setLayerButtonStyle('btnToggleWaypoints', state.waypointsVisible);
  }
  function toggleLandmarks() {
    state.landmarksVisible = !state.landmarksVisible;
    if (state.landmarksVisible) landmarkGroup.addTo(map); else map.removeLayer(landmarkGroup);
    setLayerButtonStyle('btnToggleLandmarks', state.landmarksVisible);
  }
  function toggleTrafficLayer() {
    state.trafficVisible = !state.trafficVisible;
    if (state.trafficVisible) trafficGroup.addTo(map); else map.removeLayer(trafficGroup);
    setLayerButtonStyle('btnToggleTraffic', state.trafficVisible);
  }

  function setBaseMap(idx) {
    state.mapStyleIdx = idx % BASE_MAPS.length;
    const style = BASE_MAPS[state.mapStyleIdx];
    if (baseTileLayer) {
      map.removeLayer(baseTileLayer);
      baseTileLayer = null;
    }
    if (style.id === 'vector') {
      if (vectorBaseGroup && !map.hasLayer(vectorBaseGroup)) vectorBaseGroup.addTo(map);
    } else {
      if (vectorBaseGroup && map.hasLayer(vectorBaseGroup)) map.removeLayer(vectorBaseGroup);
      baseTileLayer = L.tileLayer(style.url, { attribution: style.attr, maxZoom: 18, className: style.className || '' }).addTo(map);
      baseTileLayer.bringToBack();
    }
    document.querySelectorAll('[data-map-style]').forEach((btn) => {
      const active = Number(btn.getAttribute('data-map-style')) === state.mapStyleIdx;
      btn.className = active
        ? 'py-1.5 px-2.5 rounded-lg text-[11px] font-semibold border theme-btn-active'
        : 'py-1.5 px-2.5 rounded-lg text-[11px] font-semibold cmd-btn';
    });
  }

  function applyTheme(themeKey) {
    const theme = THEMES[themeKey] || THEMES.skydrink;
    if (!theme) return;
    state.themeKey = theme.key;
    const root = document.documentElement;
    root.style.setProperty('--accent', theme.accent);
    root.style.setProperty('--accent-2', theme.accent2);
    root.style.setProperty('--accent-glow', theme.glow);
    root.style.setProperty('--accent-soft', theme.soft);
    root.style.setProperty('--accent-border', theme.border);

    document.querySelectorAll('[data-theme-btn]').forEach((btn) => {
      const active = btn.getAttribute('data-theme-btn') === theme.key;
      btn.classList.toggle('ring-2', active);
      btn.classList.toggle('ring-white/80', active);
      btn.classList.toggle('opacity-75', !active);
    });

    document.getElementById('profGradStop1').setAttribute('stop-color', theme.accent);
    document.getElementById('profGradStop2').setAttribute('stop-color', theme.accent);
    document.getElementById('profLine').setAttribute('stroke', theme.accent);
    document.getElementById('profFlownLine').setAttribute('stroke', theme.accent2);
    document.getElementById('profPlaneDot').setAttribute('stroke', theme.accent);
    if (routePlannedLine) routePlannedLine.setStyle({ color: theme.accent });
    if (routeFlownLine) routeFlownLine.setStyle({ color: theme.accent2 });
    renderLandmarkPins();
    updateFlightDisplay();
  }

  function updateExternalLinksForCallsign(cs) {
    const clean = cs.trim().toUpperCase();
    document.getElementById('linkFlightAware').href = `https://www.flightaware.com/live/flight/${encodeURIComponent(clean)}`;
    document.getElementById('linkFlightAwareText').textContent = `FlightAware — ${clean}`;
    document.getElementById('linkFr24').href = `https://www.flightradar24.com/${encodeURIComponent(clean)}`;
    document.getElementById('linkFr24Text').textContent = `Flightradar24 — ${clean}`;
    document.getElementById('linkAdsbLolText').textContent = `adsb.lol — Search ${clean}`;
  }

  function applyTrip(req, opts = {}) {
    const resolved = wasmSetTrip({ ...req, nowMs: Date.now() });
    TRIP = resolved;
    state.leg = 'outbound';
    state.callsign = resolved.flight;
    state.liveAdsbData = null;
    state.planeTrail = [];
    state.lastPhaseKey = null;
    state.lastLiveLocked = false;
    state.announced100Mi = false;
    state.lastAnnouncedLandmarkId = null;
    state.wxOrigSummary = '';
    state.wxDestSummary = '';
    state.isScrubbing = false;
    if (state.isPlayingSim) toggleTimePlay();

    hydrateTripUI();
    renderTripLayers();
    updateFlightDisplay();
    resetChatForRoom();
    pollChatMessages(true);
    fetchNwsWeather(TRIP.origin.icao, 'Orig');
    fetchNwsWeather(TRIP.destination.icao, 'Dest');
    pollLiveAdsb();

    if (opts.updateUrl !== false) {
      const qs = new URLSearchParams(resolved.queryString ? resolved.queryString.slice(1) : '');
      if (state.themeKey !== 'skydrink') qs.set('theme', state.themeKey);
      if (state.muted) qs.set('mute', '1');
      const nextUrl = qs.toString() ? `${window.location.pathname}?${qs.toString()}` : window.location.pathname;
      window.history.replaceState({}, '', nextUrl);
    }
  }

  function handleTripFormSubmit(event) {
    event.preventDefault();
    state.userHasInteracted = true;
    const flight = wasmSanitizeCallsign(document.getElementById('tripFlight').value || '');
    const from = (document.getElementById('tripFrom').value || '').trim().toUpperCase();
    const to = (document.getElementById('tripTo').value || '').trim().toUpperCase();
    const depGate = (document.getElementById('tripDepGate').value || '').trim();
    const arrGate = (document.getElementById('tripArrGate').value || '').trim();
    const depVal = document.getElementById('tripDepTime').value;
    const arrVal = document.getElementById('tripArrTime').value;

    applyTrip({
      flight: flight || 'UAL1017',
      from: from || 'PHX',
      to: to || 'IAD',
      depGate: depGate || undefined,
      arrGate: arrGate || undefined,
      depMs: depVal ? Date.parse(depVal) : undefined,
      arrMs: arrVal ? Date.parse(arrVal) : undefined
    });
    closeAllDrawers();
    showToast(`Tracking ${TRIP.flight} (${TRIP.origin.iata} → ${TRIP.destination.iata})`);
  }

  function switchLeg(leg) {
    if (!TRIP) return;
    state.liveAdsbData = null;
    state.planeTrail = [];
    state.leg = leg;
    const btnOut = document.getElementById('btnModeOutbound');
    const btnIn = document.getElementById('btnModeInbound');
    const banner = document.getElementById('inboundBanner');

    if (leg === 'inbound' && TRIP.inboundFlight) {
      state.callsign = TRIP.inboundFlight;
      document.getElementById('headerFlightTitle').textContent = state.callsign;
      document.getElementById('inboundBannerTitle').textContent = `Incoming Plane (${state.callsign})`;
      document.getElementById('inboundBannerSub').textContent = `Arriving at ${TRIP.origin.iata} ${TRIP.origin.gate} before turnaround.`;
      document.getElementById('inboundFaLink').href = `https://www.flightaware.com/live/flight/${encodeURIComponent(state.callsign)}`;
      banner.classList.remove('hidden');
      btnIn.className = 'flex-1 py-1.5 px-2 rounded-lg text-[11px] font-board font-bold border theme-btn-active';
      btnOut.className = 'flex-1 py-1.5 px-2 rounded-lg text-[11px] font-board font-semibold cmd-btn';
      focusCamera('origin');
    } else {
      state.leg = 'outbound';
      state.callsign = TRIP.flight;
      document.getElementById('headerFlightTitle').textContent = state.callsign;
      banner.classList.add('hidden');
      btnOut.className = 'flex-1 py-1.5 px-2 rounded-lg text-[11px] font-board font-bold border theme-btn-active';
      btnIn.className = 'flex-1 py-1.5 px-2 rounded-lg text-[11px] font-board font-semibold cmd-btn';
      focusCamera('route');
    }
    updateExternalLinksForCallsign(state.callsign);
    updateFlightDisplay();
    resetChatForRoom();
    pollChatMessages(true);
    pollLiveAdsb();
    closeAllDrawers();
  }

  function saveFeedSettings() {
    state.useBuiltinProxy = document.getElementById('chkBuiltinProxy').checked;
    state.useOpenSky = document.getElementById('chkOpenSky').checked;
    state.proxyUrl = document.getElementById('inputProxyUrl').value.trim();
    closeAllDrawers();
    showToast('Polling live ADS-B feed...');
    pollLiveAdsb();
  }

  function switchSidebarTab(tab) {
    ['telemetry', 'airports', 'journey'].forEach((t) => {
      const cap = t.charAt(0).toUpperCase() + t.slice(1);
      const btn = document.getElementById(`tabBtn${cap}`);
      const panel = document.getElementById(`tabPanel${cap}`);
      if (t === tab) {
        btn.className = 'py-1.5 px-2 rounded-lg text-xs font-semibold border transition-all theme-btn-active';
        panel.classList.remove('hidden');
      } else {
        btn.className = 'py-1.5 px-2 rounded-lg text-xs font-semibold text-slate-400 hover:text-slate-200 border border-transparent transition-all';
        panel.classList.add('hidden');
      }
    });
  }

  function zoomToLandmark(id) {
    if (!TRIP || !map) return;
    const lm = TRIP.landmarks.find((item) => item.id === id);
    if (!lm) return;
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
      btn.textContent = '⏸';
      btn.className = 'py-0.5 px-2 rounded-lg text-[10px] font-board font-bold border theme-btn-active';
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
      btn.textContent = '▶ 60×';
      btn.className = 'cmd-btn px-2 py-0.5 rounded-lg text-[10px] font-board font-semibold';
    }
  }

  function snapToRealTime() {
    if (state.isPlayingSim) toggleTimePlay();
    state.isScrubbing = false;
    updateFlightDisplay();
    showToast('Snapped to Real-Time Clock');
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
    copyTextSafe(lastShareText || 'get in nerd, we\'re skydrinking.', 'Copied flight update!');
  }

  function copyShareableTripLink() {
    if (!TRIP) return;
    const qs = new URLSearchParams(TRIP.queryString ? TRIP.queryString.slice(1) : '');
    if (!qs.has('flight')) {
      qs.set('flight', TRIP.flight);
      qs.set('from', TRIP.origin.iata);
      qs.set('to', TRIP.destination.iata);
    }
    if (state.themeKey !== 'skydrink') qs.set('theme', state.themeKey);
    const fullUrl = `${window.location.origin}${window.location.pathname}?${qs.toString()}`;
    copyTextSafe(fullUrl, 'Copied shareable friend link!');
  }

  function copyWorkerSnippet() {
    const code = `export default {
  async fetch(request) {
    const url = new URL(request.url);
    if (!url.pathname.startsWith('/v2/')) return new Response('Forbidden', { status: 403 });
    const upstream = await fetch(\`https://api.adsb.lol\${url.pathname}\${url.search}\`, {
      headers: { 'User-Agent': 'skydrinking-radar/3.0' }
    });
    const headers = new Headers(upstream.headers);
    headers.set('Access-Control-Allow-Origin', '*');
    return new Response(upstream.body, { status: upstream.status, headers });
  }
};`;
    copyTextSafe(code, 'Copied Cloudflare Worker JS!');
  }

  Object.assign(window, {
    toggleMasthead,
    toggleDrawer,
    closeAllDrawers,
    toggleBoardPanel,
    toggleScrubber,
    triggerPaAnnouncement,
    requestLivePilotPa,
    hidePaBanner,
    togglePaVoice,
    toggleMuteAudio,
    saveChatNickFromInput,
    editChatNick,
    handleChatSubmit,
    focusCamera,
    toggleWeatherRadar,
    toggleWaypoints,
    toggleLandmarks,
    toggleTrafficLayer,
    setBaseMap,
    applyTheme,
    handleTripFormSubmit,
    switchLeg,
    saveFeedSettings,
    switchSidebarTab,
    zoomToLandmark,
    zoomToNextLandmark,
    toggleTimePlay,
    snapToRealTime,
    copyStatusUpdate,
    copyShareableTripLink,
    copyWorkerSnippet
  });

  function parseInitialTripFromUrl() {
    const flight = urlParams.get('flight');
    const from = urlParams.get('from');
    const to = urlParams.get('to');
    const depRaw = urlParams.get('dep');
    const arrRaw = urlParams.get('arr');
    const dgate = urlParams.get('dgate');
    const agate = urlParams.get('agate');
    const aircraft = urlParams.get('aircraft');
    const depMs = depRaw ? (Number.isFinite(Number(depRaw)) ? Number(depRaw) : Date.parse(depRaw)) : undefined;
    const arrMs = arrRaw ? (Number.isFinite(Number(arrRaw)) ? Number(arrRaw) : Date.parse(arrRaw)) : undefined;

    if (!flight && !from && !to && !depMs && !arrMs && !dgate && !agate) {
      return null;
    }
    return {
      flight: flight || undefined,
      from: from || undefined,
      to: to || undefined,
      depMs: Number.isFinite(depMs) ? depMs : undefined,
      arrMs: Number.isFinite(arrMs) ? arrMs : undefined,
      depGate: dgate || undefined,
      arrGate: agate || undefined,
      aircraft: aircraft || undefined
    };
  }

  async function boot() {
    try {
      await loadWasmCore();
      BOOT = wasmBootstrap();
      THEMES = Object.fromEntries(BOOT.themes.map((t) => [t.key, t]));
      PA_ANNOUNCEMENTS = BOOT.paAnnouncements;

      // Populate airport datalist for friend-flight builder
      const dl = document.getElementById('airportOptions');
      if (dl && BOOT.airports) {
        dl.innerHTML = BOOT.airports
          .map((a) => `<option value="${a.iata}">${a.iata} — ${a.city} (${a.name})</option>`)
          .join('');
      }

      const initialTheme = urlParams.get('theme');
      if (initialTheme && THEMES[initialTheme]) state.themeKey = initialTheme;

      const muteBtn = document.getElementById('btnMuteAudio');
      if (muteBtn) muteBtn.textContent = state.muted ? '🔇 MUTE' : '🔊 ON';

      try {
        const savedNick = (localStorage.getItem('skydrinking_nick') || '').trim().slice(0, 20);
        if (savedNick) state.chatNick = savedNick;
      } catch (_e) { /* ignore storage restrictions */ }
      syncChatNickUI();

      engineStats.ready = true;
      engineStats.version = BOOT.engine.version;
      engineStats.bootstrapCounts = {
        themes: BOOT.themes.length,
        airports: BOOT.airports.length,
        pa: BOOT.paAnnouncements.length,
        stateLabels: BOOT.usStateLabels.length,
        hubs: BOOT.usAviationHubs.length
      };

      setBoardOpen(isDesktopLayout());
      initMap();

      const customReq = parseInitialTripFromUrl();
      if (customReq) {
        applyTrip(customReq, { updateUrl: false });
      } else {
        TRIP = BOOT.trip;
        state.callsign = TRIP.flight;
        hydrateTripUI();
        renderTripLayers();
      }
      applyTheme(state.themeKey);

      // Unlock audio/speech on first user gesture
      document.addEventListener('pointerdown', () => { state.userHasInteracted = true; }, { once: true });
      document.addEventListener('keydown', (e) => {
        if (e.key === 'Escape') closeAllDrawers();
      });

      const scrubber = document.getElementById('flightScrubber');
      scrubber.addEventListener('input', (e) => {
        state.userHasInteracted = true;
        setMastheadCompact(true);
        if (state.isPlayingSim) toggleTimePlay();
        state.isScrubbing = true;
        state.scrubFraction = Number(e.target.value) / 1000;
        updateFlightDisplay();
      });

      const sidebarScroll = document.getElementById('sidebarScroll');
      if (sidebarScroll) {
        sidebarScroll.addEventListener('scroll', () => {
          if (!isFinePointer && sidebarScroll.scrollTop > 12) setMastheadCompact(true);
        }, { passive: true });
      }

      window.addEventListener('resize', () => {
        if (map) map.invalidateSize();
      });

      updateFlightDisplay();
      renderAmbientTraffic();
      resetChatForRoom();
      pollChatMessages(true);
      fetchNwsWeather(TRIP.origin.icao, 'Orig');
      fetchNwsWeather(TRIP.destination.icao, 'Dest');
      pollLiveAdsb();

      setInterval(() => {
        if (!state.isPlayingSim) updateFlightDisplay();
      }, 2000);
      setInterval(() => {
        if (!state.liveAdsbData) renderAmbientTraffic();
      }, 3000);
      setInterval(() => {
        state.chatPollTick += 1;
        if (state.openDrawer === 'chat' || (!document.hidden && state.chatPollTick % 4 === 0)) {
          pollChatMessages(false);
        }
      }, 5000);
      setInterval(pollLiveAdsb, 12000);
      setInterval(() => {
        if (TRIP) {
          fetchNwsWeather(TRIP.origin.icao, 'Orig');
          fetchNwsWeather(TRIP.destination.icao, 'Dest');
        }
      }, 180000);
    } catch (err) {
      console.error('skydrinking v3 WASM boot failed:', err);
      const el = document.getElementById('valWasmEngine');
      if (el) el.textContent = 'WASM boot error';
      showToast('Failed to load Rust/WASM core');
    }
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', boot);
  } else {
    boot();
  }
})();
