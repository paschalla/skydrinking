// Cloudflare Pages Function: On-the-fly Live Pilot PA powered by Cloudflare Workers AI
// Route: POST /api/pa
// Requires Pages AI binding `AI` (`ai_bindings: { "AI": {} }`).
// Security: Same-origin guard, bounded JSON payload, strict allowlisted telemetry fields only
// (never accepts or injects untrusted chat/shoutbox messages).

const MODELS = [
  '@cf/meta/llama-3.1-8b-instruct-fast',
  '@cf/meta/llama-3.2-3b-instruct',
];

const MAX_BODY_BYTES = 4096;

const ALLOWED_ORIGINS = [
  'https://skydrinking.cargoship.lol',
  'https://skydrinking.pages.dev',
];

function isAllowedOrigin(origin) {
  if (!origin) return true; // non-browser / direct curl health checks
  if (ALLOWED_ORIGINS.includes(origin)) return true;
  if (/^https:\/\/[a-z0-9-]+\.skydrinking\.pages\.dev$/i.test(origin)) return true;
  if (/^http:\/\/(localhost|127\.0\.0\.1)(:\d+)?$/i.test(origin)) return true;
  return false;
}

function cleanStr(val, maxLen = 60, fallback = '') {
  if (typeof val !== 'string') return fallback;
  const s = val.replace(/[\x00-\x1f\x7f]+/g, ' ').replace(/\s+/g, ' ').trim();
  return s ? s.slice(0, maxLen) : fallback;
}

function cleanNum(val, min, max) {
  const n = Number(val);
  if (!Number.isFinite(n)) return null;
  return Math.max(min, Math.min(max, Math.round(n)));
}

function cleanPilotSpeech(raw) {
  if (typeof raw !== 'string') return '';
  let text = raw.trim();
  // Strip wrapping quotes if the model added them
  if ((text.startsWith('"') && text.endsWith('"')) || (text.startsWith("'") && text.endsWith("'"))) {
    text = text.slice(1, -1).trim();
  }
  // Strip common stage directions, markdown, or role prefixes
  text = text
    .replace(/^(captain|pilot|first officer|pa|announcement)\s*:\s*/i, '')
    .replace(/[\*\[\(](ding|chime|bing|bong|clicks?\s*mic|static|pa\s*chime)[^\]\)\*]*[\*\]\)]/gi, '')
    .replace(/[*_`#]/g, '')
    .replace(/\s+/g, ' ')
    .trim();
  if (text.length > 420) {
    const cut = text.slice(0, 420);
    const lastEnd = Math.max(cut.lastIndexOf('.'), cut.lastIndexOf('!'), cut.lastIndexOf('?'));
    text = lastEnd > 80 ? cut.slice(0, lastEnd + 1) : cut.trim();
  }
  return text;
}

function jsonResp(status, body) {
  return new Response(JSON.stringify(body), {
    status,
    headers: {
      'Content-Type': 'application/json; charset=utf-8',
      'Cache-Control': 'no-store',
      'X-Content-Type-Options': 'nosniff',
    },
  });
}

export async function onRequest(context) {
  const { request, env } = context;

  if (request.method !== 'POST') {
    return jsonResp(405, { ok: false, error: 'Method not allowed', reason: 'method_not_allowed' });
  }

  const origin = request.headers.get('Origin') || '';
  if (!isAllowedOrigin(origin)) {
    return jsonResp(403, { ok: false, error: 'Origin not allowed', reason: 'forbidden_origin' });
  }

  if (!env || !env.AI || typeof env.AI.run !== 'function') {
    return jsonResp(503, {
      ok: false,
      error: 'Workers AI binding unavailable',
      reason: 'ai_binding_missing',
    });
  }

  const rawBody = await request.text();
  if (!rawBody || rawBody.length > MAX_BODY_BYTES) {
    return jsonResp(413, { ok: false, error: 'Invalid telemetry payload size', reason: 'bad_payload' });
  }

  let data;
  try {
    data = JSON.parse(rawBody);
  } catch (_e) {
    return jsonResp(400, { ok: false, error: 'Malformed JSON', reason: 'bad_json' });
  }
  if (!data || typeof data !== 'object') {
    return jsonResp(400, { ok: false, error: 'JSON object required', reason: 'bad_json' });
  }

  // Strict allowlist of live flight telemetry fields only
  const t = {
    flight: cleanStr(data.flight, 12, 'UAL1017'),
    from: cleanStr(data.from, 6, 'PHX'),
    fromName: cleanStr(data.fromName, 48, ''),
    to: cleanStr(data.to, 6, 'IAD'),
    toName: cleanStr(data.toName, 48, ''),
    aircraft: cleanStr(data.aircraft, 24, 'B739'),
    phaseKey: cleanStr(data.phaseKey, 24, 'cruise'),
    phaseLabel: cleanStr(data.phaseLabel, 48, 'Cruising Enroute'),
    altFt: cleanNum(data.altFt, 0, 60000),
    gsMph: cleanNum(data.gsMph, 0, 900),
    hdgDeg: cleanNum(data.hdgDeg, 0, 360),
    distRemMi: cleanNum(data.distRemMi, 0, 15000),
    etaText: cleanStr(data.etaText, 32, ''),
    region: cleanStr(data.region, 64, ''),
    drinkStatus: cleanStr(data.drinkStatus, 40, ''),
    nextLandmark: cleanStr(data.nextLandmark, 64, ''),
    nextLandmarkSide: cleanStr(data.nextLandmarkSide, 16, ''),
    nextLandmarkDistMi: cleanNum(data.nextLandmarkDistMi, 0, 5000),
    destWx: cleanStr(data.destWx, 80, ''),
    trigger: cleanStr(data.trigger, 40, 'manual_brief'),
    isLive: Boolean(data.isLive),
    variation: cleanNum(data.variation, 0, 9999) ?? Math.floor(Math.random() * 1000),
  };

  const facts = [
    `Flight: ${t.flight} (${t.from}${t.fromName ? ' ' + t.fromName : ''} to ${t.to}${t.toName ? ' ' + t.toName : ''}, aircraft ${t.aircraft})`,
    `Feed: ${t.isLive ? 'Live ADS-B transponder lock' : 'Filed schedule estimate'}`,
    `Status: ${t.phaseLabel} (phase=${t.phaseKey}, trigger=${t.trigger})`,
  ];
  if (t.altFt !== null) facts.push(`Altitude: ${t.altFt.toLocaleString('en-US')} ft`);
  if (t.gsMph !== null) facts.push(`Groundspeed: ${t.gsMph} mph`);
  if (t.distRemMi !== null) facts.push(`Distance remaining: ${t.distRemMi.toLocaleString('en-US')} miles`);
  if (t.etaText) facts.push(`ETA: ${t.etaText}`);
  if (t.region) facts.push(`Current area: ${t.region}`);
  if (t.drinkStatus) facts.push(`Cabin beverage phase: ${t.drinkStatus}`);
  if (t.nextLandmark) {
    const side = t.nextLandmarkSide ? ` on the ${t.nextLandmarkSide.toLowerCase()} side` : '';
    const dist = t.nextLandmarkDistMi !== null ? ` (${t.nextLandmarkDistMi} mi away)` : '';
    facts.push(`Upcoming window sight: ${t.nextLandmark}${side}${dist}`);
  }
  if (t.destWx) facts.push(`Destination weather at ${t.to}: ${t.destWx}`);

  const systemPrompt = [
    'You are the captain or first officer speaking directly to passengers over the cabin PA microphone.',
    'Persona: calm, chill, warm, witty bro or sis who happens to be flying the jet today—light skydrinking humor, grounded in easygoing real-pilot cadence ("Folks, flight deck here..."), never corny or frantic.',
    'Strict output rules:',
    '- Reply with ONLY 2 to 3 natural spoken sentences of plain English prose (roughly 35 to 60 words).',
    '- NO markdown, NO asterisks, NO quotation marks around the speech, NO emojis, NO sound effects or stage directions like [ding], *chime*, or "Pilot:".',
    '- Weave in at least two concrete live facts from the flight data (altitude, speed, remaining miles, ETA, region, destination weather, or window landmark & side).',
    '- Match the trigger naturally (e.g. shout out a nearby window sight or milestone if that triggered the call).',
    '- Keep phrasing fresh every time; never invent emergencies or contradict the telemetry.',
  ].join('\n');

  const userPrompt = `Live cockpit telemetry (take #${t.variation}):\n${facts.join('\n')}\n\nGive a quick, natural cabin PA update right now.`;

  const t0 = Date.now();
  let lastErr = 'unknown_ai_error';

  for (const model of MODELS) {
    try {
      const result = await env.AI.run(model, {
        messages: [
          { role: 'system', content: systemPrompt },
          { role: 'user', content: userPrompt },
        ],
        max_tokens: 135,
        temperature: 0.88,
      });

      const rawText =
        typeof result === 'string'
          ? result
          : (result && (result.response || result.text || result.choices?.[0]?.message?.content)) || '';
      const text = cleanPilotSpeech(rawText);

      if (text && text.length >= 20) {
        return jsonResp(200, {
          ok: true,
          text,
          model,
          latencyMs: Date.now() - t0,
        });
      }
      lastErr = `${model}: empty_response`;
    } catch (err) {
      lastErr = `${model}: ${err && err.message ? String(err.message).slice(0, 120) : 'inference_failed'}`;
    }
  }

  return jsonResp(503, {
    ok: false,
    error: 'Workers AI inference failed',
    reason: lastErr,
  });
}
