// Where am I, and what address is that? window.Geo
// LIVE (the page opened from a file or your own server): the browser's real location, and a real address search (Photon, OpenStreetMap data).
// Preview (inside Claude): location and other sites are blocked, so it uses made-up addresses and says so.
(function () {
  const LIVE = !window.claude && window.top === window, API = 'https://photon.komoot.io', known = new Map(), key = a => String(a || '').trim().toLowerCase();
  const put = (addr, o) => { known.set(key(addr), o); return { addr, ...o }; };
  const line = f => { const p = f.properties, road = [p.housenumber, p.street].filter(Boolean).join(' ') || (p.osm_key === 'highway' ? p.name : ''), name = p.name && p.name !== road && p.osm_key !== 'highway' ? p.name : '', area = [p.city || p.town || p.village || p.district || p.county, [p.state, p.postcode].filter(Boolean).join(' ')]; return [...new Set([name, road, ...area].filter(Boolean))].join(', '); };
  const get = async (path, stop) => { const r = await fetch(API + path, { signal: stop, referrerPolicy: 'no-referrer', credentials: 'omit' }); if (!r.ok) throw Error(r.status); return (await r.json()).features.map(f => { const [lng, lat] = f.geometry.coordinates; return put(line(f), { lat, lng, real: true }); }).filter((x, i, l) => x.addr && l.findIndex(y => y.addr === x.addr) === i); };
  let here = null;
  // Asks the browser. Fails with 'blocked', 'slow' or 'off'.
  const where = () => LIVE ? new Promise((ok, no) => { if (!navigator.geolocation) return no('off'); navigator.geolocation.getCurrentPosition(async p => { here = { lat: p.coords.latitude, lng: p.coords.longitude, acc: Math.round(p.coords.accuracy) }; let addr = ''; try { addr = (await get(`/reverse?lat=${here.lat.toFixed(5)}&lon=${here.lng.toFixed(5)}&limit=1`))[0]?.addr; } catch { } addr = addr || `${here.lat.toFixed(5)}, ${here.lng.toFixed(5)}`; ok({ ...put(addr, { lat: here.lat, lng: here.lng, real: true }), acc: here.acc }); }, e => no(e.code === 1 ? 'blocked' : e.code === 3 ? 'slow' : 'off'), { enableHighAccuracy: true, timeout: 15000, maximumAge: 60000 }); }) : new Promise(ok => setTimeout(() => ok({ ...put('18 Alder Court, Larkfield', { x: 130, y: D.HY[4] }), acc: 12, sample: true }), 900));
  const ST = ['Alder Court', 'Birch Row', 'Chapel Street', 'Copper Lane', 'Exchange Place', 'Foundry Road', 'Garden Street', 'Harbor Walk', 'Kiln Street', 'Lowell Street', 'Market Street', 'Meridian Square', 'Mill Road', 'Orchard Avenue', 'Park Avenue', 'Quarry Road', 'Quay Street', 'Station Road', 'Tannery Way', 'Weaver Lane'];
  let stop; const find = async q => { q = q.trim(); if (q.length < 3) return [];
    if (LIVE) { stop?.abort(); stop = new AbortController(); return get(`/api/?q=${encodeURIComponent(q)}&limit=5${here ? `&lat=${here.lat.toFixed(2)}&lon=${here.lng.toFixed(2)}` : ''}`, stop.signal); }
    const m = q.match(/^(\d+)?\s*(.*)$/), n = m[1] || '', w = m[2].replace(/,.*$/, '').toLowerCase(); return ST.map((s, i) => [s, i]).filter(([s]) => !w || s.toLowerCase().split(' ').some(p => p.startsWith(w)) || s.toLowerCase().startsWith(w)).slice(0, 5).map(([s, i]) => put(`${n || 10 + i * 7} ${s}, Larkfield`, { x: 90 + i * 211 % 820, y: D.HY[i % 6] })); };
  // Road distance is only known in the made-up town. Real places get a rough guess from the straight line.
  const miles = (a, b) => { if (!a || !b) return null; if (a.real && b.real) { const r = Math.PI / 180, h = Math.sin((b.lat - a.lat) * r / 2) ** 2 + Math.cos(a.lat * r) * Math.cos(b.lat * r) * Math.sin((b.lng - a.lng) * r / 2) ** 2, m = 7917.5 * Math.asin(Math.sqrt(h)) * 1.3; return m < .05 ? null : m; } return a.real || b.real ? null : D.miles(a, b); };
  window.Geo = { LIVE, where, find, miles, at: a => known.get(key(a)) };
})();
