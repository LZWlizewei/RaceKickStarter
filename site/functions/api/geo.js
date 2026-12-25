const ZH_COUNTRIES = new Set(['CN', 'HK', 'MO', 'TW']);

export function onRequestGet({ request }) {
  const raw = request.cf?.country || request.headers.get('cf-ipcountry') || '';
  const country = typeof raw === 'string' && /^[A-Za-z]{2}$/.test(raw) ? raw.toUpperCase() : null;

  // Exclude Cloudflare sentinel codes (XX = unknown, T1 = Tor)
  const validCountry = country && country !== 'XX' && country !== 'T1' ? country : null;
  const lang = validCountry ? (ZH_COUNTRIES.has(validCountry) ? 'zh' : 'en') : null;

  return new Response(
    JSON.stringify({
      country: validCountry,
      lang,
      source: 'cloudflare',
    }),
    {
      status: 200,
      headers: {
        'Content-Type': 'application/json; charset=utf-8',
        'Cache-Control': 'no-store, max-age=0',
      },
    }
  );
}
