const REPO = 'LZWlizewei/RaceKickStarter';
const GITHUB_API_URL = `https://api.github.com/repos/${REPO}/releases/latest`;
const CACHE_KEY_URL = 'https://rks-edge-cache.internal/api/release-latest';
const CACHE_TTL_SECONDS = 600; // 10 minutes

function pickReleasePayload(data) {
  const assets = Array.isArray(data?.assets) ? data.assets : [];
  const inst = assets.find((a) => typeof a?.name === 'string' && a.name.endsWith('_x64-setup.exe'));
  const port = assets.find(
    (a) => typeof a?.name === 'string' && a.name.endsWith('-windows-x64-portable.zip')
  );

  return {
    source: 'cloudflare',
    tag: typeof data?.tag_name === 'string' ? data.tag_name : null,
    htmlUrl:
      typeof data?.html_url === 'string'
        ? data.html_url
        : `https://github.com/${REPO}/releases`,
    installer: inst
      ? {
          name: inst.name,
          size: typeof inst.size === 'number' ? inst.size : null,
          githubUrl: inst.browser_download_url,
        }
      : null,
    portable: port
      ? {
          name: port.name,
          size: typeof port.size === 'number' ? port.size : null,
          githubUrl: port.browser_download_url,
        }
      : null,
  };
}

export async function onRequestGet(context) {
  const cache = typeof caches !== 'undefined' ? caches.default : null;
  const cacheKey = new Request(CACHE_KEY_URL, { method: 'GET' });

  if (cache) {
    const cached = await cache.match(cacheKey);
    if (cached) {
      return cached;
    }
  }

  try {
    const upstream = await fetch(GITHUB_API_URL, {
      headers: {
        Accept: 'application/vnd.github+json',
        'User-Agent': 'RaceKickStarter-Pages',
      },
    });

    if (!upstream.ok) {
      return new Response(JSON.stringify({ error: 'Upstream release unavailable' }), {
        status: 502,
        headers: {
          'Content-Type': 'application/json; charset=utf-8',
          'Cache-Control': 'no-store',
        },
      });
    }

    const raw = await upstream.json();
    const payload = pickReleasePayload(raw);

    const response = new Response(JSON.stringify(payload), {
      status: 200,
      headers: {
        'Content-Type': 'application/json; charset=utf-8',
        'Cache-Control': `public, max-age=${CACHE_TTL_SECONDS}, s-maxage=${CACHE_TTL_SECONDS}`,
      },
    });

    if (cache && typeof context?.waitUntil === 'function') {
      context.waitUntil(cache.put(cacheKey, response.clone()));
    }

    return response;
  } catch {
    return new Response(JSON.stringify({ error: 'Failed to reach GitHub API' }), {
      status: 502,
      headers: {
        'Content-Type': 'application/json; charset=utf-8',
        'Cache-Control': 'no-store',
      },
    });
  }
}
