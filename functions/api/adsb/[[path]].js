// Cloudflare Pages Function: strict read-only proxy for api.adsb.lol
// Routes: /api/adsb/v2/callsign/<CS> | /hex/<HEX> | /reg/<REG> | /point/<lat>/<lon>/<dist<=50>

const ALLOWED_PATTERNS = [
  /^v2\/callsign\/[A-Za-z0-9]{1,10}$/,
  /^v2\/hex\/[A-Fa-f0-9]{6}$/,
  /^v2\/reg\/[A-Za-z0-9-]{2,12}$/,
  /^v2\/point\/-?\d+(?:\.\d+)?\/-?\d+(?:\.\d+)?\/(\d{1,2})$/,
];

export async function onRequest(context) {
  const { request, params } = context;

  if (request.method !== 'GET' && request.method !== 'HEAD') {
    return new Response(JSON.stringify({ error: 'Method not allowed' }), {
      status: 405,
      headers: {
        'Content-Type': 'application/json; charset=utf-8',
        'X-Skydrinking-Proxy': 'pages-fn',
      },
    });
  }

  const rawParts = Array.isArray(params.path) ? params.path : (params.path ? [params.path] : []);
  const relPath = rawParts.map((s) => decodeURIComponent(s)).join('/');

  let allowed = false;
  for (const re of ALLOWED_PATTERNS) {
    const m = relPath.match(re);
    if (m) {
      if (m[1] !== undefined) {
        const radiusNm = Number(m[1]);
        if (!Number.isFinite(radiusNm) || radiusNm < 1 || radiusNm > 50) {
          return new Response(JSON.stringify({ error: 'Point radius must be between 1 and 50 NM' }), {
            status: 403,
            headers: {
              'Content-Type': 'application/json; charset=utf-8',
              'X-Skydrinking-Proxy': 'pages-fn',
            },
          });
        }
      }
      allowed = true;
      break;
    }
  }

  if (!allowed) {
    return new Response(JSON.stringify({ error: 'Forbidden proxy path' }), {
      status: 403,
      headers: {
        'Content-Type': 'application/json; charset=utf-8',
        'X-Skydrinking-Proxy': 'pages-fn',
      },
    });
  }

  try {
    const upstream = await fetch(`https://api.adsb.lol/${relPath}`, {
      headers: {
        'User-Agent': 'skydrinking-radar/3.0',
        Accept: 'application/json',
      },
      cf: { cacheTtl: 8, cacheEverything: true },
    });
    const body = await upstream.text();
    return new Response(body, {
      status: upstream.status,
      headers: {
        'Content-Type': 'application/json; charset=utf-8',
        'Cache-Control': 'public, max-age=8',
        'X-Content-Type-Options': 'nosniff',
        'X-Skydrinking-Proxy': 'pages-fn',
      },
    });
  } catch (err) {
    return new Response(JSON.stringify({ error: 'Upstream adsb.lol unavailable' }), {
      status: 502,
      headers: {
        'Content-Type': 'application/json; charset=utf-8',
        'X-Skydrinking-Proxy': 'pages-fn',
      },
    });
  }
}
