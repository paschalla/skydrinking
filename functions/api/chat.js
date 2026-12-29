// Cloudflare Pages Function: No-credential Cabin Shoutbox Proxy
// Routes: GET /api/chat?room=<FLIGHT> | POST /api/chat
// Proxies cleanly to aw's SQLite shoutbox backend (port 47196 via cloudflared-proj)
// authenticated with secret env var CHAT_BACKEND_TOKEN.

const ROOM_RE = /^[A-Z0-9]{2,10}$/;
const MAX_BODY_BYTES = 2048;

const ALLOWED_ORIGINS = [
  'https://skydrinking.cargoship.lol',
  'https://skydrinking.pages.dev',
];

function isAllowedOrigin(origin) {
  if (!origin) return true;
  if (ALLOWED_ORIGINS.includes(origin)) return true;
  if (/^https:\/\/[a-z0-9-]+\.skydrinking\.pages\.dev$/i.test(origin)) return true;
  if (/^http:\/\/(localhost|127\.0\.0\.1)(:\d+)?$/i.test(origin)) return true;
  return false;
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

async function hashClient(ip, room) {
  const bytes = new TextEncoder().encode(`${ip || 'anon'}:${room}`);
  const digest = await crypto.subtle.digest('SHA-256', bytes);
  return Array.from(new Uint8Array(digest))
    .slice(0, 8)
    .map((b) => b.toString(16).padStart(2, '0'))
    .join('');
}

export async function onRequest(context) {
  const { request, env } = context;

  const backendUrl = (env && env.CHAT_BACKEND_URL ? String(env.CHAT_BACKEND_URL) : '').replace(/\/$/, '');
  const backendToken = env && env.CHAT_BACKEND_TOKEN ? String(env.CHAT_BACKEND_TOKEN).trim() : '';

  if (!backendUrl || !backendToken) {
    return jsonResp(503, { ok: false, error: 'Cabin shoutbox backend not configured' });
  }

  if (request.method === 'GET') {
    const url = new URL(request.url);
    const room = (url.searchParams.get('room') || '').trim().toUpperCase();
    if (!ROOM_RE.test(room)) {
      return jsonResp(400, { ok: false, error: 'Invalid room code' });
    }
    const after = Math.max(0, parseInt(url.searchParams.get('after') || '0', 10) || 0);
    const limit = Math.max(1, Math.min(80, parseInt(url.searchParams.get('limit') || '60', 10) || 60));

    try {
      const upstream = await fetch(
        `${backendUrl}/messages?room=${encodeURIComponent(room)}&limit=${limit}&after=${after}`,
        {
          headers: { 'X-Chat-Token': backendToken, Accept: 'application/json' },
        }
      );
      const text = await upstream.text();
      return new Response(text, {
        status: upstream.status,
        headers: {
          'Content-Type': 'application/json; charset=utf-8',
          'Cache-Control': 'no-store',
          'X-Content-Type-Options': 'nosniff',
        },
      });
    } catch (_err) {
      return jsonResp(503, { ok: false, error: 'Cabin intercom temporarily offline' });
    }
  }

  if (request.method === 'POST') {
    const origin = request.headers.get('Origin') || '';
    if (!isAllowedOrigin(origin)) {
      return jsonResp(403, { ok: false, error: 'Origin not allowed' });
    }

    const raw = await request.text();
    if (!raw || raw.length > MAX_BODY_BYTES) {
      return jsonResp(413, { ok: false, error: 'Message payload too large or empty' });
    }

    let body;
    try {
      body = JSON.parse(raw);
    } catch (_e) {
      return jsonResp(400, { ok: false, error: 'Invalid JSON' });
    }

    const room = typeof body?.room === 'string' ? body.room.trim().toUpperCase() : '';
    const nick = typeof body?.nick === 'string' ? body.nick.replace(/[\x00-\x1f\x7f]+/g, ' ').trim() : '';
    const text = typeof body?.text === 'string' ? body.text.replace(/[\x00-\x1f\x7f]+/g, ' ').trim() : '';

    if (!ROOM_RE.test(room)) {
      return jsonResp(400, { ok: false, error: 'Room must be 2-10 letters/numbers' });
    }
    if (!nick || nick.length > 20) {
      return jsonResp(400, { ok: false, error: 'Nickname must be 1-20 characters' });
    }
    if (!text || text.length > 240) {
      return jsonResp(400, { ok: false, error: 'Message must be 1-240 characters' });
    }

    const clientHash = await hashClient(request.headers.get('CF-Connecting-IP'), room);

    try {
      const upstream = await fetch(`${backendUrl}/messages`, {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json; charset=utf-8',
          'X-Chat-Token': backendToken,
          'X-Client-Hash': clientHash,
        },
        body: JSON.stringify({ room, nick, text }),
      });
      const respText = await upstream.text();
      return new Response(respText, {
        status: upstream.status,
        headers: {
          'Content-Type': 'application/json; charset=utf-8',
          'Cache-Control': 'no-store',
          'X-Content-Type-Options': 'nosniff',
        },
      });
    } catch (_err) {
      return jsonResp(503, { ok: false, error: 'Cabin intercom temporarily offline' });
    }
  }

  return jsonResp(405, { ok: false, error: 'Method not allowed' });
}
