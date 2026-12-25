import type { Lang } from './i18n';

export interface GeoDetectionResult {
  lang: Lang;
  country: string | null;
  source: 'url' | 'manual' | 'ip' | 'browser';
}

const ZH_COUNTRIES = new Set(['CN', 'HK', 'MO', 'TW']);
const MANUAL_KEY = 'rks-site-lang-manual';
const GEO_CACHE_KEY = 'rks-site-ip-geo';

export function getInitialSyncLocale(): GeoDetectionResult {
  if (typeof window === 'undefined') {
    return { lang: 'en', country: null, source: 'browser' };
  }

  const param = new URLSearchParams(window.location.search).get('lang');
  if (param === 'zh' || param === 'en') {
    return { lang: param, country: null, source: 'url' };
  }

  try {
    const manual = localStorage.getItem(MANUAL_KEY);
    if (manual === 'zh' || manual === 'en') {
      return { lang: manual, country: null, source: 'manual' };
    }
  } catch {
    // ignore storage restrictions
  }

  try {
    const cached = sessionStorage.getItem(GEO_CACHE_KEY);
    if (cached) {
      const parsed = JSON.parse(cached) as { country?: string; lang?: Lang };
      if (parsed.lang === 'zh' || parsed.lang === 'en') {
        return { lang: parsed.lang, country: parsed.country ?? null, source: 'ip' };
      }
    }
  } catch {
    // ignore cache parse errors
  }

  const browserLang = (navigator.language || '').toLowerCase().startsWith('zh') ? 'zh' : 'en';
  return { lang: browserLang, country: null, source: 'browser' };
}

export function saveManualLang(lang: Lang): void {
  try {
    localStorage.setItem(MANUAL_KEY, lang);
  } catch {
    // ignore
  }
}

async function fetchJsonWithTimeout(url: string, timeoutMs = 2400): Promise<Record<string, unknown> | null> {
  const controller = new AbortController();
  const timer = window.setTimeout(() => controller.abort(), timeoutMs);
  try {
    const res = await fetch(url, {
      signal: controller.signal,
      headers: { Accept: 'application/json' },
    });
    if (!res.ok) return null;
    return (await res.json()) as Record<string, unknown>;
  } catch {
    return null;
  } finally {
    window.clearTimeout(timer);
  }
}

/**
 * Resolves visitor country from IP:
 * 1. First queries same-origin Cloudflare Pages Edge Function (/api/geo -> CF-IPCountry),
 *    which has zero third-party latency and is never blocked in mainland China.
 * 2. Falls back to public HTTPS IP geolocation providers when hosted on GitHub Pages.
 * Maps CN/HK/MO/TW -> 'zh', all others -> 'en'.
 */
export async function detectLocaleByIp(base = '/'): Promise<GeoDetectionResult | null> {
  const normalizedBase = base.endsWith('/') ? base : `${base}/`;
  const providers: Array<{ url: string; timeoutMs: number; pick: (d: Record<string, unknown>) => unknown }> = [
    { url: `${normalizedBase}api/geo`, timeoutMs: 1500, pick: (d) => d.country },
    { url: 'https://api.country.is/', timeoutMs: 2400, pick: (d) => d.country },
    { url: 'https://get.geojs.io/v1/ip/country.json', timeoutMs: 2400, pick: (d) => d.country },
    { url: 'https://ipwho.is/?fields=country_code', timeoutMs: 2400, pick: (d) => d.country_code },
  ];

  for (const provider of providers) {
    const data = await fetchJsonWithTimeout(provider.url, provider.timeoutMs);
    if (!data) continue;
    const raw = provider.pick(data);
    if (typeof raw === 'string' && /^[A-Za-z]{2}$/.test(raw)) {
      const country = raw.toUpperCase();
      if (country === 'XX' || country === 'T1') continue;
      const lang: Lang = ZH_COUNTRIES.has(country) ? 'zh' : 'en';
      try {
        sessionStorage.setItem(GEO_CACHE_KEY, JSON.stringify({ country, lang }));
      } catch {
        // ignore
      }
      return { lang, country, source: 'ip' };
    }
  }

  return null;
}
