// Made-up sample data, rates, currencies, and the import/export code the mockup runs for real.
// Plain script (window.D). Everyone and everywhere in here is invented.
(function () {
  const MIN = 6e4, DAY = 864e5, NOW = new Date(2026, 11, 31, 14, 20).getTime();
  const esc = s => String(s ?? '').replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
  let seed = 7; const rnd = () => (seed = (seed * 16807) % 2147483647) / 2147483647, pick = a => a[Math.floor(rnd() * a.length)];

  // ---- the made-up town: a 1000 x 640 road grid; every site sits on an east-west road ----
  const VX = [70, 210, 340, 480, 610, 760, 900], HY = [80, 190, 300, 400, 500, 590], MI = .0215;
  function route(a, b) {
    if (!a || !b) return [];
    const mid = (a.x + b.x) / 2, vx = a.y === b.y ? null : VX.reduce((p, v) => Math.abs(v - mid) < Math.abs(p - mid) ? v : p);
    return vx === null ? [[a.x, a.y], [b.x, b.y]] : [[a.x, a.y], [vx, a.y], [vx, b.y], [b.x, b.y]];
  }
  const len = p => p.reduce((s, q, i) => i ? s + Math.hypot(q[0] - p[i - 1][0], q[1] - p[i - 1][1]) : 0, 0);
  const miles = (a, b) => Math.max(.3, Math.round(len(route(a, b)) * MI * 10) / 10);
  const ll = s => { s.lat = +(41.92 - s.y * .00031).toFixed(5); s.lng = +(-93.94 + s.x * .00042).toFixed(5); return s; };

  // Kinds of trips. pay: 'std' uses the company rate, a number is its own rate, 'none' is not paid back.
  const KINDS = [['client', 'Client visit', 'std'], ['job', 'Job site', 'std'], ['delivery', 'Delivery or pickup', 'std'], ['office', 'Office and meetings', 'std'], ['training', 'Training', 'std'], ['commute', 'Commute', 'none'], ['personal', 'Personal', 'none']].map(([id, name, pay]) => ({ id, name, pay }));
  const kindFor = s => ({ Client: 'client', 'Job site': 'job', Supplier: 'delivery', Warehouse: 'delivery', Office: 'office' })[s.type] || 'client';
  const TYPES = ['Client', 'Job site', 'Office', 'Warehouse', 'Supplier', 'Parking', 'Home', 'Other'];
  const S0 = [
    ['home', 'Home', 'Home', '18 Alder Court', 130, 4], ['depot', 'Northbeam Depot', 'Warehouse', '200 Foundry Road', 300, 2], ['office', 'Northbeam Office', 'Office', '1 Meridian Square', 480, 1],
    ['clinic', 'Kiln Street Clinic', 'Client', '410 Kiln Street', 700, 1], ['quarry', 'Quarry Road Substation', 'Job site', '77 Quarry Road', 860, 4], ['tower', 'Larkfield Tower', 'Client', '9 Exchange Place', 560, 3],
    ['mill', 'Old Mill Lofts', 'Job site', '31 Weaver Lane', 400, 5], ['parts', 'Brightline Parts', 'Supplier', '58 Tannery Way', 170, 0], ['school', 'Ashdown School', 'Client', '120 Orchard Avenue', 820, 0]];
  const mkSites = () => S0.map(([id, name, type, street, x, h], i) => ll({ id, name, type, addr: street + ', Larkfield', x, y: HY[h], radius: type === 'Job site' ? 200 : 100, tags: { clinic: ['Monthly service'], quarry: ['Hard hat'], tower: ['Paid parking'], mill: ['Phase 2'] }[id] || [], note: { quarry: 'Gate code is on the work order. Park by the east fence.', tower: 'Garage on Exchange Place, first 15 minutes free.' }[id] || '', pinned: i === 1 || i === 4, hide: id === 'home' ? 'name' : '', alias: id === 'home' ? 'Home' : '', visits: [212, 188, 64, 23, 17, 31, 12, 9, 6][i], last: NOW - [0, 0, 1, 0, 1, 2, 3, 6, 9][i] * DAY, status: 'ok' }));

  // day offset, start, from, to, kind, purpose, project, parking, tolls, how it was recorded
  const T0 = [
    [0, '07:52', 'home', 'depot', 'commute', '', '', 0, 0, 'auto'], [0, '08:41', 'depot', 'clinic', 'business', 'Boiler service', 'NB-1042', 0, 0, 'auto'], [0, '11:16', 'clinic', 'tower', 'business', 'Site survey', 'NB-1077', 14, 0, 'auto'],
    [1, '07:58', 'home', 'depot', 'commute', '', '', 0, 0, 'auto'], [1, '09:05', 'depot', 'quarry', 'business', 'Panel replacement', 'NB-1061', 0, 2.75, 'auto'], [1, '12:22', 'office', 'tower', null, '', '', 9.5, 0, 'auto'], [1, '15:10', 'tower', 'depot', null, '', '', 0, 0, 'auto'], [1, '17:04', 'depot', 'home', 'commute', '', '', 0, 0, 'auto'],
    [2, '08:12', 'home', 'mill', 'business', 'Lift inspection', 'NB-1055', 6, 0, 'auto'], [2, '11:40', 'mill', 'parts', 'business', 'Pick up valves', 'NB-1055', 0, 0, 'manual'], [2, '13:15', 'parts', 'tower', 'business', 'Drop off parts', 'NB-1077', 14, 0, 'auto'], [2, '18:40', 'tower', 'home', 'personal', '', '', 0, 0, 'auto'],
    [3, '08:02', 'home', 'depot', 'commute', '', '', 0, 0, 'auto'], [3, '09:20', 'depot', 'mill', 'business', 'Lift inspection', 'NB-1055', 6, 0, 'odometer'], [3, '14:30', 'mill', 'office', 'business', 'Year-end planning', 'Internal', 0, 0, 'auto'], [3, '17:12', 'office', 'home', 'commute', '', '', 0, 0, 'auto'],
    [7, '09:10', 'depot', 'school', 'business', 'Heating fault', 'NB-1039', 0, 0, 'auto'], [7, '12:05', 'school', 'clinic', 'business', 'Quote visit', 'NB-1042', 3.5, 0, 'auto'], [8, '08:35', 'depot', 'tower', 'business', 'Fire panel test', 'NB-1077', 14, 0, 'auto'], [8, '13:50', 'tower', 'quarry', null, '', '', 0, 2.75, 'auto'],
    ...[10, 13, 14, 15, 16, 17, 20, 21, 22, 23, 24, 27, 28].flatMap((d, i) => [[d, '08:30', 'depot', ['clinic', 'quarry', 'clinic', 'mill', 'tower'][i % 5], 'business', ['Boiler service', 'Panel replacement', 'Boiler service', 'Lift inspection', 'Fire panel test'][i % 5], ['NB-1042', 'NB-1061', 'NB-1042', 'NB-1055', 'NB-1077'][i % 5], i % 5 === 4 ? 14 : 0, i % 5 === 1 ? 2.75 : 0, 'auto'], [d, '14:05', ['clinic', 'quarry', 'clinic', 'mill', 'tower'][i % 5], 'depot', 'business', 'Back to the depot', ['NB-1042', 'NB-1061', 'NB-1042', 'NB-1055', 'NB-1077'][i % 5], 0, 0, 'auto']]),
    [9, '08:20', 'depot', 'school', 'business', 'Heating fault', 'NB-1039', 0, 0, 'auto'], [9, '10:55', 'school', 'parts', 'business', 'Return faulty pump', 'NB-1039', 0, 0, 'auto']];
  const at = (off, hm) => { const [h, m] = hm.split(':'), d = new Date(NOW); return new Date(d.getFullYear(), d.getMonth(), d.getDate() - off, h, m).getTime(); };
  const mkTrip = (o, sites) => { const a = sites.get(o.from), b = sites.get(o.to); if (o.kind === 'business') o.kind = kindFor(o.purpose === 'Back to the depot' ? a : b); const mi = o.mi ?? miles(a, b); return { purpose: '', project: '', vehicle: 'van', parking: 0, tolls: 0, src: 'auto', pax: 0, note: '', edited: false, kind: null, ...o, mi, gps: o.gps ?? mi, dur: o.dur ?? Math.round(mi / 27 * 60 + 3) }; };
  const CATS = { parking: 'Parking', toll: 'Tolls', fuel: 'Fuel', charge: 'EV charging', food: 'Meals', other: 'Other' };
  const PURP = ['Boiler service', 'Site survey', 'Panel replacement', 'Lift inspection', 'Quote visit', 'Fire panel test', 'Pick up parts', 'Client meeting', 'Heating fault'], PROJ = ['NB-1039', 'NB-1042', 'NB-1055', 'NB-1061', 'NB-1077', 'Internal'];
  const FIRST = ['Maya', 'Idris', 'Noor', 'Tomas', 'Yuki', 'Priya', 'Oskar', 'Lena', 'Kwame', 'Sofia', 'Ravi', 'Hana', 'Felix', 'Amara', 'Jonas', 'Elif'], LAST = ['Torres', 'Bello', 'Haddad', 'Novak', 'Arai', 'Menon', 'Lindqvist', 'Fischer', 'Owusu', 'Marchetti', 'Iyer', 'Kovacs', 'Brandt', 'Nwosu', 'Eriksen', 'Demir'], TEAMS = ['Field service', 'Sales', 'Installations', 'Inspections'], REG = ['United States', 'United Kingdom', 'Canada', 'Germany', 'Australia'];

  function load(size) {
    seed = 7;
    if (size === 'none') return { sites: [], trips: [], exps: [], people: [] };
    const sites = mkSites(), by = new Map(sites.map(s => [s.id, s])), trips = T0.map((r, i) => mkTrip({ id: 't' + i, start: at(r[0], r[1]), from: r[2], to: r[3], kind: r[4], purpose: r[5], project: r[6], parking: r[7], tolls: r[8], src: r[9] }, by));
    trips.find(t => t.purpose === 'Pick up valves').edited = true; trips.find(t => t.src === 'odometer').odo = [48210, 48210 + trips.find(t => t.src === 'odometer').mi];
    const exps = []; let n = 0;
    const fromTrip = t => { if (t.parking) exps.push({ id: 'x' + n++, at: t.start + t.dur * MIN, cat: 'parking', amt: t.parking, cur: 'USD', trip: t.id, site: t.to, note: '', receipt: n % 7 !== 1 }); if (t.tolls) exps.push({ id: 'x' + n++, at: t.start, cat: 'toll', amt: t.tolls, cur: 'USD', trip: t.id, site: t.to, note: 'Quarry Bridge', receipt: true }); };
    trips.forEach(fromTrip);
    exps.push({ id: 'x' + n++, at: at(4, '16:20'), cat: 'fuel', amt: 52.1, cur: 'USD', site: 'depot', note: 'Company van', receipt: true }, { id: 'x' + n++, at: at(8, '18:05'), cat: 'parking', amt: 21, cur: 'CAD', site: '', note: 'Airport car park, Toronto visit', receipt: true }, { id: 'x' + n++, at: at(9, '12:30'), cat: 'food', amt: 18.4, cur: 'EUR', site: '', note: 'Lunch with supplier', receipt: false });
    let people = [['Maya Torres', 0, 0, 'draft', []], ['Idris Bello', 0, 1, 'waiting', []], ['Noor Haddad', 1, 0, 'waiting', ['2 receipts missing']], ['Tomas Novak', 2, 3, 'waiting', ['One drive is 31% longer than the usual route']], ['Yuki Arai', 1, 2, 'approved', []], ['Priya Menon', 3, 0, 'draft', []]].map(([name, tm, rg, state, flags], i) => ({ id: 'p' + i, name, team: TEAMS[tm], region: REG[rg], state, flags, mi: [412, 655, 380, 921, 244, 130][i], exp: [73, 41, 126, 88, 12, 0][i] }));
    if (size === 'lots') {
      const A = ['North', 'East', 'West', 'Upper', 'Lower', 'Old', 'New', 'Grand', 'Little', 'High'], B = ['Mill', 'Orchard', 'Station', 'Harvest', 'Copper', 'Granite', 'Maple', 'Foundry', 'Chapel', 'Market', 'Garden', 'Summit'], C = ['Clinic', 'Tower', 'Depot', 'School', 'Works', 'Plaza', 'Yard', 'Hall', 'Lofts', 'Centre'];
      for (let i = 0; i < 5000; i++) { const b = pick(B); sites.push(ll({ id: 's' + i, name: `${pick(A)} ${b} ${pick(C)} ${100 + i}`, type: pick(TYPES.slice(0, 6)), addr: `${1 + Math.floor(rnd() * 900)} ${b} Street, Larkfield`, x: Math.round(40 + rnd() * 920), y: pick(HY), radius: 100, tags: [], note: '', pinned: false, visits: Math.floor(rnd() * 40), last: NOW - Math.floor(rnd() * 400) * DAY, status: rnd() < .004 ? 'check' : 'ok' })); }
      const m2 = new Map(sites.map(s => [s.id, s])); let t = at(10, '17:30'), prev = 'depot';
      for (let i = 0; i < 20000; i++) { const to = sites[Math.floor(rnd() * 400)].id; if (to === prev) continue; const r = rnd(); const d = new Date(t); if (d.getHours() < 8) t -= 14 * 60 * MIN; const tr = mkTrip({ id: 'g' + i, start: t, from: to, to: prev, kind: r < .7 ? 'business' : r < .84 ? 'commute' : r < .995 ? 'personal' : null, purpose: r < .7 ? pick(PURP) : '', project: r < .7 ? pick(PROJ) : '', parking: rnd() < .06 ? 4 + Math.floor(rnd() * 20) : 0, src: rnd() < .95 ? 'auto' : 'manual' }, m2); trips.push(tr); fromTrip(tr); prev = to; t -= (tr.dur + 20 + rnd() * 110) * MIN; }
      people = people.concat(Array.from({ length: 1194 }, (_, i) => { const r = rnd(); return { id: 'q' + i, name: `${pick(FIRST)} ${pick(LAST)}`, team: pick(TEAMS), region: pick(REG), state: r < .3 ? 'waiting' : r < .86 ? 'approved' : r < .9 ? 'back' : 'draft', flags: rnd() < .05 ? [pick(['Receipt missing', 'Weekend drives', 'Distance higher than usual', 'Submitted late'])] : [], mi: Math.round(80 + rnd() * 1400), exp: Math.round(rnd() * 160) }; }));
    }
    return { sites, trips, exps, people };
  }

  // ---- published rates, checked on 31 December 2026. A drive uses the rate of the day it was driven. ----
  // [from date, first-tier rate, second-tier rate]; per = unit; cap = where the second tier starts
  const RATES = {
    us: { name: 'United States, IRS business rate', cur: 'USD', per: 'mi', steps: [['2026-01-01', .725], ['2026-07-01', .76], ['2027-01-01', .765]], cap: 0 },
    uk: { name: 'United Kingdom, HMRC cars and vans', cur: 'GBP', per: 'mi', steps: [['2011-04-06', .45, .25], ['2026-04-06', .55, .25]], cap: 10000 },
    ca: { name: 'Canada, provinces', cur: 'CAD', per: 'km', steps: [['2026-01-01', .73, .67], ['2027-01-01', .77, .71]], cap: 5000 },
    au: { name: 'Australia, ATO cents per km', cur: 'AUD', per: 'km', steps: [['2025-07-01', .88], ['2026-07-01', .91]], cap: 5000, stop: true },
    custom: { name: 'Your own rate', cur: 'USD', per: 'mi', steps: [['2026-01-01', .7]], cap: 0 },
  };
  const iso = ms => { const d = new Date(ms); return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`; };
  const rateOn = (key, ms) => { const r = RATES[key], day = iso(ms); let s = r.steps[0]; for (const x of r.steps) if (x[0] <= day) s = x; return s; };

  // Sample exchange rates: units per 1 US dollar. The real app fetches daily reference rates.
  const FX = { USD: 1, EUR: .86, GBP: .75, CAD: 1.38, AUD: 1.51, NZD: 1.71, CHF: .8, JPY: 152, CNY: 7.1, INR: 88, MXN: 18.4, BRL: 5.4, SEK: 9.5, NOK: 10.1, DKK: 6.4, PLN: 3.65, CZK: 21, HUF: 336, RON: 4.4, TRY: 42, ZAR: 17.4, NGN: 1460, KES: 129, AED: 3.67, SAR: 3.75, ILS: 3.3, SGD: 1.29, HKD: 7.8, KRW: 1410, THB: 32.5, PHP: 58, IDR: 16600, MYR: 4.2 };
  let codes; try { codes = Intl.supportedValuesOf('currency'); } catch { codes = Object.keys(FX); }
  const curName = c => { try { return new Intl.DisplayNames('en', { type: 'currency' }).of(c); } catch { return c; } };

  // ---- reading pasted text and files ----
  const FIELDS = {
    sites: { name: ['name', 'site', 'title', 'label', 'location', 'customer', 'place'], addr: ['address', 'street', 'addr', 'full address'], city: ['city', 'town'], type: ['type', 'category', 'kind'], lat: ['lat', 'latitude', 'y'], lng: ['lng', 'lon', 'long', 'longitude', 'x'], tags: ['tags', 'tag', 'group', 'labels'], note: ['note', 'notes', 'description', 'comment'] },
    trips: { date: ['date', 'day', 'start date', 'start'], from: ['from', 'origin', 'start location', 'start address'], to: ['to', 'destination', 'end location', 'end address'], dist: ['distance', 'miles', 'mi', 'km', 'kilometers', 'kilometres'], purpose: ['purpose', 'reason', 'category', 'notes'], parking: ['parking', 'parking cost'] },
  };
  const LABEL = { name: 'Name', addr: 'Address', city: 'City', type: 'Type', lat: 'Latitude', lng: 'Longitude', tags: 'Tags', note: 'Note', date: 'Date', from: 'From', to: 'To', dist: 'Distance', purpose: 'Purpose', parking: 'Parking cost' };
  function split(text, d) {
    const rows = [[]]; let cell = '', q = false;
    for (let i = 0; i < text.length; i++) { const c = text[i];
      if (q) { if (c === '"') { if (text[i + 1] === '"') { cell += '"'; i++; } else q = false; } else cell += c; }
      else if (c === '"' && !cell.trim()) { q = true; cell = ''; } else if (c === d) { rows.at(-1).push(cell.trim()); cell = ''; }
      else if (c === '\n') { rows.at(-1).push(cell.trim()); cell = ''; rows.push([]); } else if (c !== '\r') cell += c; }
    rows.at(-1).push(cell.trim()); return rows.filter(r => r.some(Boolean));
  }
  const COORD = /^\s*(-?\d{1,2}\.\d+)\s*[, ]\s*(-?\d{1,3}\.\d+)\s*$/, LINK = /[@=\/](-?\d{1,2}\.\d{3,}),(-?\d{1,3}\.\d{3,})/;
  // Returns { format, cols, rows, map } where map says which column feeds which field.
  function parse(text, kind) {
    text = String(text).trim(); if (!text) return null;
    const table = (format, objs) => { const cols = [...new Set(objs.flatMap(o => Object.keys(o)))]; return finish(format, cols, objs.map(o => cols.map(c => String(o[c] ?? '')))); };
    const finish = (format, cols, rows) => { const map = {}; for (const [k, names] of Object.entries(FIELDS[kind])) { let i = cols.findIndex((c, i) => names.includes(c.toLowerCase().trim()) && !Object.values(map).includes(i)); if (i < 0) i = cols.findIndex((c, i) => names.some(n => n.length > 3 && c.toLowerCase().includes(n)) && !Object.values(map).includes(i)); map[k] = i; } return { format, cols, rows, map, unit: cols.some(c => /km|kilomet/i.test(c)) ? 'km' : cols.some(c => /\bmi\b|mile/i.test(c)) ? 'mi' : null }; };
    if (/^[\[{]/.test(text)) { try { const j = JSON.parse(text);
      if (j.type === 'FeatureCollection' || j.type === 'Feature') return table('GeoJSON', (j.features || [j]).map(f => ({ ...f.properties, lat: f.geometry?.coordinates?.[1], lng: f.geometry?.coordinates?.[0] })));
      return table('JSON', Array.isArray(j) ? j : j.sites || j.trips || [j]); } catch { return { error: 'This looks like JSON, but it isn\u2019t complete. Check that all of it was copied.' }; } }
    if (text[0] === '<') { const x = new DOMParser().parseFromString(text, 'text/xml'); if (x.querySelector('parsererror')) return { error: 'This looks like KML or GPX, but it isn\u2019t complete.' };
      const t = (n, s) => n.getElementsByTagName(s)[0]?.textContent.trim() || '';
      const pm = [...x.getElementsByTagName('Placemark')]; if (pm.length) return table('KML', pm.map(p => { const c = t(p, 'coordinates').split(','); return { name: t(p, 'name'), address: t(p, 'address'), note: t(p, 'description'), lat: c[1], lng: c[0] }; }));
      const w = [...x.getElementsByTagName('wpt')]; if (w.length) return table('GPX', w.map(p => ({ name: t(p, 'name'), note: t(p, 'desc'), lat: p.getAttribute('lat'), lng: p.getAttribute('lon') }))); return { error: 'No places found in this file.' }; }
    const lines = text.split(/\r?\n/).filter(l => l.trim()), d = text.includes('\t') ? '\t' : lines[0].includes(';') ? ';' : ',';
    const grid = split(text, d), known = Object.values(FIELDS[kind]).flat(), head = grid[0].filter(c => known.includes(c.toLowerCase())).length;
    if (head >= 1 && grid.length > 1 && grid[0].length > 1) return finish(d === '\t' ? 'Spreadsheet rows' : 'CSV', grid[0], grid.slice(1));
    if (d === '\t') { const n = Math.max(...grid.map(r => r.length)), keys = kind === 'sites' ? ['Name', 'Address', 'Type', 'Tags'] : ['Date', 'From', 'To', 'Distance', 'Purpose']; return finish('Spreadsheet rows', Array.from({ length: n }, (_, i) => keys[i] || 'Column ' + (i + 1)), grid); }
    if (kind === 'trips') return finish('CSV', ['Date', 'From', 'To', 'Distance', 'Purpose'], grid);
    return table('List of addresses', lines.map(l => { const c = l.match(COORD) || l.match(LINK); if (c) return { name: '', address: '', lat: c[1], lng: c[2] }; const m = l.match(/^(.+?)\s*[:|\u2013]\s*(.+)$/); return m ? { name: m[1], address: m[2] } : { name: '', address: l.trim() }; }));
  }

  // ---- writing files ----
  const safe = v => /^[=+@\t]/.test(v) || (/^-/.test(v) && isNaN(v)) ? "'" + v : v;  // stops a spreadsheet running text as a formula
  const cell = (v, d) => { v = typeof v === 'number' ? String(v) : safe(String(v ?? '')); return v.includes(d) || /["\n]/.test(v) ? '"' + v.replace(/"/g, '""') + '"' : v; };
  const csv = (cols, rows, d = ',') => [cols, ...rows].map(r => r.map(c => cell(c, d)).join(d)).join('\n');
  function sitesTo(fmt, l) {
    const cols = ['Name', 'Address', 'Type', 'Latitude', 'Longitude', 'Tags', 'Note'], rows = l.map(s => [s.name, s.addr, s.type, s.lat, s.lng, (s.tags || []).join('; '), s.note]);
    if (fmt === 'geojson') return JSON.stringify({ type: 'FeatureCollection', features: l.map(s => ({ type: 'Feature', geometry: { type: 'Point', coordinates: [s.lng, s.lat] }, properties: { name: s.name, address: s.addr, type: s.type, tags: (s.tags || []).join('; '), note: s.note } })) }, null, 2);
    if (fmt === 'json') return JSON.stringify(l.map(s => ({ name: s.name, address: s.addr, type: s.type, lat: s.lat, lng: s.lng, tags: (s.tags || []).join('; '), note: s.note })), null, 2);
    if (fmt === 'kml') return `<?xml version="1.0" encoding="UTF-8"?>\n<kml xmlns="http://www.opengis.net/kml/2.2"><Document>\n${l.map(s => `  <Placemark><name>${esc(s.name)}</name><address>${esc(s.addr)}</address><description>${esc(s.note)}</description><Point><coordinates>${s.lng},${s.lat}</coordinates></Point></Placemark>`).join('\n')}\n</Document></kml>`;
    if (fmt === 'gpx') return `<?xml version="1.0" encoding="UTF-8"?>\n<gpx version="1.1" creator="FluidMileage" xmlns="http://www.topografix.com/GPX/1/1">\n${l.map(s => `  <wpt lat="${s.lat}" lon="${s.lng}"><name>${esc(s.name)}</name><desc>${esc(s.note)}</desc></wpt>`).join('\n')}\n</gpx>`;
    if (fmt === 'lines') return l.map(s => `${s.name}: ${s.addr}`).join('\n');
    return csv(cols, rows, fmt === 'tsv' ? '\t' : ',');
  }
  window.D = { KINDS, NOW, MIN, DAY, VX, HY, MI, TYPES, CATS, RATES, FX, FIELDS, LABEL, codes, curName, esc, iso, route, len, miles, ll, mkTrip, load, rateOn, parse, csv, sitesTo };
})();
