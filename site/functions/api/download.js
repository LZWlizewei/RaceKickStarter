const REPO = 'LZWlizewei/RaceKickStarter';
const GITHUB_API_URL = `https://api.github.com/repos/${REPO}/releases/latest`;
const ALLOWED_PREFIX = `https://github.com/${REPO}/releases/download/`;
const RELEASES_FALLBACK_URL = `https://github.com/${REPO}/releases/latest`;
const RELEASE_CACHE_KEY_URL = 'https://rks-edge-cache.internal/api/release-latest';
const RELEASE_TTL_SECONDS = 600;
const ASSET_EDGE_TTL_SECONDS = 604800; // 7 days (release binaries are immutable per tag)

async function getLatestRelease(context, cache) {
  const cacheKey = new Request(RELEASE_CACHE_KEY_URL, { method: 'GET' });
  if (cache) {
    const cached = await cache.match(cacheKey);
    if (cached) {
      try {
        return await cached.json();
      } catch {
        // fall through and refresh
      }
    }
  }

  const upstream = await fetch(GITHUB_API_URL, {
    headers: {
      Accept: 'application/vnd.github+json',
      'User-Agent': 'RaceKickStarter-Pages',
    },
  });

  if (!upstream.ok) return null;
  const data = await upstream.json();
  const assets = Array.isArray(data?.assets) ? data.assets : [];
  const inst = assets.find((a) => typeof a?.name === 'string' && a.name.endsWith('_x64-setup.exe'));
  const port = assets.find(
    (a) => typeof a?.name === 'string' && a.name.endsWith('-windows-x64-portable.zip')
  );

  const payload = {
    source: 'cloudflare',
    tag: typeof data?.tag_name === 'string' ? data.tag_name : null,
    htmlUrl: typeof data?.html_url === 'string' ? data.html_url : RELEASES_FALLBACK_URL,
    installer: inst ? { name: inst.name, githubUrl: inst.browser_download_url } : null,
    portable: port ? { name: port.name, githubUrl: port.browser_download_url } : null,
  };

  if (cache && typeof context?.waitUntil === 'function') {
    const cacheResp = new Response(JSON.stringify(payload), {
      status: 200,
      headers: {
        'Content-Type': 'application/json; charset=utf-8',
        'Cache-Control': `public, max-age=${RELEASE_TTL_SECONDS}, s-maxage=${RELEASE_TTL_SECONDS}`,
      },
    });
    context.waitUntil(cache.put(cacheKey, cacheResp));
  }

  return payload;
}

function sanitizeFilename(name) {
  return String(name || 'RaceKickStarter').replace(/[^A-Za-z0-9._-]/g, '_');
}

async function handleDownload(context, isHead) {
  const { request } = context;
  const url = new URL(request.url);
  const type = url.searchParams.get('type');

  if (type !== 'installer' && type !== 'portable') {
    return new Response('Invalid download type. Expected installer or portable.', {
      status: 400,
      headers: { 'Content-Type': 'text/plain; charset=utf-8' },
    });
  }

  const cache = typeof caches !== 'undefined' ? caches.default : null;

  let release;
  try {
    release = await getLatestRelease(context, cache);
  } catch {
    return Response.redirect(RELEASES_FALLBACK_URL, 302);
  }

  const target = type === 'installer' ? release?.installer : release?.portable;
  if (!target?.githubUrl || !target.githubUrl.startsWith(ALLOWED_PREFIX)) {
    return Response.redirect(release?.htmlUrl || RELEASES_FALLBACK_URL, 302);
  }

  // Strictly restrict edge proxy streaming to mainland China (CN) visitors;
  // redirect all other regions directly to GitHub Releases.
  const rawCountry = request.cf?.country || request.headers.get('cf-ipcountry') || '';
  const cfCountry =
    typeof rawCountry === 'string' && /^[A-Za-z]{2}$/.test(rawCountry)
      ? rawCountry.toUpperCase()
      : null;
  if (cfCountry && cfCountry !== 'CN') {
    return new Response(null, {
      status: 302,
      headers: {
        Location: target.githubUrl,
        'Cache-Control': 'no-store, max-age=0',
      },
    });
  }

  const safeName = sanitizeFilename(target.name);
  const tagSegment = encodeURIComponent(release.tag || 'latest');
  const assetCacheKey = new Request(
    `https://rks-edge-cache.internal/releases/${tagSegment}/${encodeURIComponent(safeName)}`,
    { method: 'GET' }
  );

  // Serve directly from Cloudflare edge cache on hit (zero GitHub fetch)
  if (cache && !request.headers.has('Range')) {
    const cached = await cache.match(assetCacheKey);
    if (cached) {
      if (isHead) {
        return new Response(null, { status: cached.status, headers: cached.headers });
      }
      return cached;
    }
  }

  try {
    const fetchHeaders = new Headers({
      'User-Agent': 'RaceKickStarter-Pages',
      Accept: 'application/octet-stream',
    });
    const rangeHeader = request.headers.get('Range');
    if (rangeHeader) {
      fetchHeaders.set('Range', rangeHeader);
    }

    const upstream = await fetch(target.githubUrl, {
      method: isHead ? 'HEAD' : 'GET',
      headers: fetchHeaders,
      redirect: 'follow',
    });

    if (!upstream.ok && upstream.status !== 206) {
      return Response.redirect(target.githubUrl, 302);
    }

    const headers = new Headers();
    headers.set(
      'Content-Type',
      safeName.endsWith('.zip') ? 'application/zip' : 'application/octet-stream'
    );
    headers.set('Content-Disposition', `attachment; filename="${safeName}"`);
    headers.set('X-Content-Type-Options', 'nosniff');
    headers.set('Cache-Control', `public, max-age=3600, s-maxage=${ASSET_EDGE_TTL_SECONDS}`);

    const contentLength = upstream.headers.get('Content-Length');
    if (contentLength) headers.set('Content-Length', contentLength);
    const contentRange = upstream.headers.get('Content-Range');
    if (contentRange) headers.set('Content-Range', contentRange);
    const acceptRanges = upstream.headers.get('Accept-Ranges');
    if (acceptRanges) headers.set('Accept-Ranges', acceptRanges);

    if (isHead) {
      return new Response(null, { status: upstream.status, headers });
    }

    // Stream directly to client while teeing into Cloudflare edge cache for full 200 responses
    if (
      cache &&
      upstream.status === 200 &&
      upstream.body &&
      typeof upstream.body.tee === 'function' &&
      typeof context?.waitUntil === 'function'
    ) {
      const [clientStream, cacheStream] = upstream.body.tee();
      context.waitUntil(
        cache.put(assetCacheKey, new Response(cacheStream, { status: 200, headers }))
      );
      return new Response(clientStream, { status: 200, headers });
    }

    return new Response(upstream.body, { status: upstream.status, headers });
  } catch {
    return Response.redirect(target.githubUrl, 302);
  }
}

export function onRequestGet(context) {
  return handleDownload(context, false);
}

export function onRequestHead(context) {
  return handleDownload(context, true);
}
