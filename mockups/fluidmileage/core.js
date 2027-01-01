// FluidMileage mockup, part 1: state, numbers, totals, map and small pieces. Reference only, never shipped.
const { NOW, MIN, DAY, CATS, RATES, FX, TYPES, esc, iso } = D, $ = s => document.querySelector(s), g = Icons.glyph;
const app = $('#app'), frame = $('#frame'), stage = $('#stage');
const DEF = { units: 'mi', cur: 'USD', rate: 'us', customRate: .7, fx: {}, theme: 'system', accent: 'motorway', black: false, hc: false, dys: false, motion: 'on', icon: 'gauge', tint: 'default', auto: true, density: 'comfortable', commute: true, hours: true, hStart: '07:00', hEnd: '18:30', receipt: 25, detect: 'motion', offline: false, notifSort: true, notifReport: true, notifGap: true, digest: false, vehicle: 'van', round: '1', minTrip: '.3', lock: false, updates: 'notify', beta: false, sync: false, backup: false, features: { expenses: true, team: true }, wifi: true, range: '30', both: false, fold: true, copy: { fmt: 'text', names: 'marked', fold: true, times: true, costs: true, money: true } };
const RULES0 = [
  { id: 'r1', on: true, when: 'monthEnd', n: 0, kind: '', time: '17:00', how: 'phone', nag: true },
  { id: 'r2', on: true, when: 'afterNew', n: 1, kind: '', time: '09:00', how: 'phone', nag: false },
  { id: 'r3', on: false, when: 'amount', n: 250, kind: '', time: '09:00', how: 'phone', nag: false },
];
const S = { view: 'overview', tab: 'today', size: 'few', role: 'manager', state: 'ok', ts: 1, frame: 'fit', set: structuredClone(DEF), sheets: [], q: {}, f: {}, sort: {}, grp: {}, views: {}, sel: new Set(), selecting: false, detail: {}, day: 0, page: null, tour: null, period: 0, mapView: false, heat: 'roads', submitted: false, live: null, gapsHidden: new Set(), opened: new Set(), closed: new Set(), mask: false, custom: null, rules: structuredClone(RULES0), kinds: structuredClone(D.KINDS), snooze: false };
let db = { sites: [], trips: [], exps: [], people: [] }, byId = new Map(), timers = {}, shown = {}, toastT, lastUndo;
const VEH = { van: ['Company van', 'Ford Transit, 2023'], own: ['My car', 'Skoda Octavia, 2021'], bike: ['Bicycle', 'Pays a bicycle rate'] };
const SRC = { auto: 'Tracked automatically', manual: 'Added by hand', odometer: 'From the odometer', import: 'Imported' };
const EST = 'Amounts are estimates. GPS distance, exchange rates and rounding can all be slightly off, so your payroll or accounting team has the final figure.';

// ---- numbers and words ----
const kindOf = t => S.kinds.find(k => k.id === t.kind), paid = t => { const k = kindOf(t); return !!k && k.pay !== 'none'; }, kName = t => kindOf(t)?.name || 'To sort';
const rate = () => S.set.rate === 'custom' ? { ...RATES.custom, cur: S.set.cur, per: S.set.units, steps: [['2026-01-01', S.set.customRate]] } : RATES[S.set.rate];
const stepOn = ms => S.set.rate === 'custom' ? rate().steps[0] : D.rateOn(S.set.rate, ms);
const fx = c => S.set.fx[c] ?? FX[c] ?? null, conv = (a, from, to = S.set.cur) => from === to ? a : fx(from) && fx(to) ? a / fx(from) * fx(to) : a;
const cash = (v, c, d = 2) => { try { return new Intl.NumberFormat('en-US', { style: 'currency', currency: c, ...(d === 3 && { maximumFractionDigits: 3 }) }).format(v); } catch { return v.toFixed(2) + ' ' + c; } }, money = (a, c = S.set.cur) => cash(a, c), usd = v => conv(v, 'USD');
const u = () => S.set.units, toU = mi => u() === 'km' ? mi * 1.609344 : mi, fromU = v => u() === 'km' ? v / 1.609344 : v;
const num = (n, d = 0) => n.toLocaleString('en-US', { minimumFractionDigits: d, maximumFractionDigits: d }), dist = (mi, d = +S.set.round) => `${num(toU(mi), d)} ${u()}`;
const plural = (n, w, ws = w + 's') => `${num(n)} ${n === 1 ? w : ws}`, sum = (l, f) => l.reduce((s, o) => s + f(o), 0);
const T = ms => new Date(ms).toLocaleTimeString('en-US', { hour: 'numeric', minute: '2-digit' }), dt = (ms, o = { weekday: 'short', month: 'short', day: 'numeric' }) => new Date(ms).toLocaleDateString('en-US', o), FULL = { weekday: 'long', month: 'long', day: 'numeric', year: 'numeric' }, MDY = { month: 'short', day: 'numeric', year: 'numeric' };
const day0 = ms => new Date(iso(ms) + 'T00:00').getTime(), dayName = ms => { const n = Math.round((day0(NOW) - day0(ms)) / DAY); return n === 0 ? 'Today' : n === 1 ? 'Yesterday' : dt(ms, new Date(ms).getFullYear() === 2026 ? { weekday: 'long', month: 'long', day: 'numeric' } : FULL); };
const mins = m => m >= 60 ? `${Math.floor(m / 60)} h ${Math.round(m % 60)} min` : `${Math.round(m)} min`;

// ---- place names, with hiding ----
const real = id => byId.get(id)?.name || 'Unknown place', cover = s => s.alias || (s.hide ? 'Private place' : s.type);
const nm = id => { const s = byId.get(id); return !s ? 'Unknown place' : s.hide || S.mask ? cover(s) : s.name; };
const cnm = id => { const s = byId.get(id), m = S.set.copy.names; return !s ? 'Unknown place' : m === 'show' ? s.name : m === 'all' || s.hide || S.mask ? cover(s) : s.name; };
const skipped = t => byId.get(t.from)?.hide === 'skip' || byId.get(t.to)?.hide === 'skip', counted = l => l.filter(t => !skipped(t));

// ---- totals ----
function recalc() {
  byId = new Map(db.sites.map(s => [s.id, s])); const r = rate(), used = {}, km = r.per === 'km' ? 1.609344 : 1;
  const yr = ms => { const md = iso(ms).slice(5), y = new Date(ms).getFullYear(), c = { uk: '04-06', au: '07-01' }[S.set.rate]; return c && md < c ? y - 1 : y; };
  db.trips.sort((a, b) => a.start - b.start); const seen = new Set();
  for (const t of db.trips) { t.first = !seen.has(t.to); seen.add(t.to); t.pay = 0; t.rate = null; const k = kindOf(t); if (!k || k.pay === 'none') continue; const q = t.mi * km;
    if (typeof k.pay === 'number') { t.rate = k.pay; t.own = true; t.pay = toU(t.mi) * k.pay; continue; }
    const st = stepOn(t.start), y = yr(t.start), before = used[y] || 0; used[y] = before + q; t.rate = st[1]; t.own = false; const first = r.cap ? Math.max(0, Math.min(q, r.cap - before)) : q;
    t.pay = conv(first * st[1] + (r.stop ? 0 : (q - first) * (st[2] ?? st[1])) + (S.set.rate === 'uk' ? .05 * (t.pax || 0) * q : 0), r.cur); }
  db.trips.reverse(); db.exps.sort((a, b) => b.at - a.at);
}
const month = k => { const d = new Date(2026, 11 - k, 1); return [d.getTime(), new Date(2026, 12 - k, 1).getTime(), d.toLocaleDateString('en-US', { month: 'long', year: 'numeric' })]; };
const inWords = () => ({ today: 'today', 7: 'in the last 7 days', 30: 'in the last month', month: 'this calendar month', prev: 'in the previous calendar month', quarter: 'in the last 3 months', year: 'this year', all: 'in all time' })[S.set.range] || 'from ' + range()[2];
const RANGES = { today: 'Today', 7: 'Last 7 days', 30: 'Last month', month: 'This calendar month', prev: 'Previous calendar month', quarter: 'Last 3 months', year: 'This year', all: 'All time', custom: 'Choose dates' };
function range(k = S.set.range) { const e = day0(NOW) + DAY; if (k === 'today') return [e - DAY, e, 'Today']; if (k === 'month') return month(0); if (k === 'prev') return month(1); if (k === 'year') return [new Date(2026, 0, 1).getTime(), e, '2026']; if (k === 'all') return [0, Infinity, 'All time']; if (k === 'custom' && S.custom) return [day0(S.custom[0]), day0(S.custom[1]) + DAY, `${dt(S.custom[0], MDY)} to ${dt(S.custom[1], MDY)}`]; const n = k === 'quarter' ? 91 : +k || 30; return [day0(e - n * DAY + DAY / 2), e, RANGES[k] || 'Last month']; }
const needsRec = x => !x.receipt && (conv(x.amt, x.cur, 'USD') >= S.set.receipt || x.cat === 'food');
function totals([a, b, name]) {
  const all = db.trips.filter(t => t.start >= a && t.start < b), tr = counted(all), ex = db.exps.filter(x => x.at >= a && x.at < b && !(x.site && byId.get(x.site)?.hide === 'skip')), biz = tr.filter(paid), by = {}; ex.forEach(x => by[x.cat] = (by[x.cat] || 0) + conv(x.amt, x.cur));
  const pay = sum(biz, t => t.pay), exp = sum(Object.values(by), v => v); return { name, all, tr, ex, biz, by, pay, exp, mi: sum(biz, t => t.mi), total: pay + exp, sort: tr.filter(t => !t.kind).length, noRec: ex.filter(needsRec).length, out: all.length - tr.length };
}
const pairKey = t => S.set.both ? [t.from, t.to].sort().join('|') : t.from + '|' + t.to, pairName = (t, f = nm) => `${f(t.from)} ${S.set.both ? 'and' : 'to'} ${f(t.to)}`;
const groupBy = (l, key) => { const m = new Map(); l.forEach(o => { const k = key(o); (m.get(k) || m.set(k, []).get(k)).push(o); }); return m; };
const gapsFor = l => { const s = [...l].sort((a, b) => a.start - b.start), o = []; for (let i = 1; i < s.length; i++) if (s[i].from !== s[i - 1].to && iso(s[i].start) === iso(s[i - 1].start) && !S.gapsHidden.has(s[i].id)) o.push({ from: s[i - 1].to, to: s[i].from, at: s[i - 1].start + s[i - 1].dur * MIN, next: s[i] }); return o; };

// ---- reminders to send the report ----
const WHEN = {
  monthEnd: ['At the end of the month', 'days before the last day', 0], monthStart: ['At the start of the month', 'days after the 1st', 0], monthDay: ['On a day of the month', 'day of the month', 25], lastWork: ['On the last working day of the month', '', 0],
  week: ['Every week', 'weekday', 5], twoWeeks: ['Every two weeks', 'weekday', 5], quarter: ['At the end of the quarter', 'days before the last day', 3], yearEnd: ['At the end of the year', 'days before the last day', 7], date: ['Once, on a date', 'date', ''], payroll: ['Before the payroll cut-off', 'day of the month payroll closes', 28],
  afterDrive: ['After any paid drive', 'days later', 2], afterDay: ['At the end of a day with paid drives', '', 0], afterNew: ['After driving somewhere new', 'days later', 1], afterFar: ['After a long drive', 'distance', 60], afterTrip: ['After coming home from an overnight trip', 'days later', 1],
  amount: ['When unsent money reaches an amount', 'amount', 250], miles: ['When unsent distance reaches a total', 'distance', 300], count: ['When this many drives are unsent', 'drives', 20], unsorted: ['When this many drives need sorting', 'drives', 5], old: ['When a drive has waited too long', 'days old', 45], cost: ['After paying for parking or another cost', 'days later', 0], back: ['When a report is sent back', '', 0], manual: ['Only when I ask', '', 0],
};
const WD = ['Sunday', 'Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday'];
function nextRun(r) {
  const at = d => { const [h, m] = r.time.split(':'); d.setHours(+h, +m, 0, 0); return d.getTime(); }, Y = 2026, M = 11, n = +r.n || 0, first = f => { for (let i = 0; i < 14; i++) { const v = f(i); if (v > NOW) return v; } };
  if (r.when === 'monthEnd') return first(i => at(new Date(Y, M + i + 1, -n))); if (r.when === 'monthStart') return first(i => at(new Date(Y, M + i, 1 + n))); if (r.when === 'monthDay') return first(i => at(new Date(Y, M + i, Math.min(n || 1, new Date(Y, M + i + 1, 0).getDate())))); if (r.when === 'payroll') return first(i => at(new Date(Y, M + i, Math.max(1, (n || 28) - 2))));
  if (r.when === 'lastWork') return first(i => { const d = new Date(Y, M + i + 1, 0); while (d.getDay() % 6 === 0) d.setDate(d.getDate() - 1); return at(d); }); if (r.when === 'week' || r.when === 'twoWeeks') return first(i => { const d = new Date(NOW); d.setDate(d.getDate() + (n - d.getDay() + 7) % 7 + i * 7); return at(d); });
  if (r.when === 'quarter') return first(i => at(new Date(Y, 12 + i * 3, -n))); if (r.when === 'yearEnd') return first(i => at(new Date(Y + i + 1, 0, -n))); if (r.when === 'date' && r.n) return at(new Date(r.n + 'T00:00'));
}
const ruleText = r => { const [w, unit] = WHEN[r.when], n = r.n; let s = w; if (unit === 'weekday') s += `, on ${WD[+n]}`; else if (unit === 'date') s = n ? `Once, on ${dt(new Date(n + 'T12:00').getTime(), MDY)}` : w; else if (unit === 'amount') s = `When unsent money reaches ${money(+n, S.set.cur)}`; else if (unit === 'distance') s += `: ${n} ${u()}`; else if (unit === 'drives') s = s.replace('this many', n); else if (unit === 'days old') s = `When a drive is ${n} days old and not sent`; else if (unit === 'day of the month') s = `On day ${n} of the month`; else if (r.when === 'payroll') s = `2 days before payroll closes on day ${n}`; else if (unit && +n) s += `, ${plural(+n, 'day')} ${unit.replace('days ', '')}`; return s + (r.kind ? `, for ${S.kinds.find(k => k.id === r.kind)?.name.toLowerCase()}` : ''); };
function ruleNext(r) {
  if (!r.on) return 'Off'; const x = nextRun(r); if (x) return (x - day0(NOW) < DAY ? 'Next: today at ' : x - day0(NOW) < 2 * DAY ? 'Next: tomorrow at ' : `Next: ${dt(x, { weekday: 'short', month: 'short', day: 'numeric' })} at `) + T(x); const p = totals(month(0)), l = p.biz.filter(t => !r.kind || t.kind === r.kind);
  if (r.when === 'amount') return `Now at ${money(p.total)} of ${money(+r.n)}`; if (r.when === 'miles') return `Now at ${dist(sum(l, t => t.mi), 0)} of ${r.n} ${u()}`; if (r.when === 'count') return `Now at ${l.length} of ${r.n}`; if (r.when === 'unsorted') return `Now at ${p.sort} of ${r.n}`; if (r.when === 'manual') return 'Tap Remind me on any drive';
  const paid = l.find(t => t.parking || t.tolls); if (r.when === 'afterCost' || r.when === 'cost') { if (paid) return `Last match: ${nm(paid.to)}, ${dt(paid.start)}`; } const hit = { afterNew: l.find(t => t.first), afterFar: l.find(t => toU(t.mi) >= +r.n), afterDrive: l[0], afterDay: l[0] }[r.when]; return hit ? `Last match: ${nm(hit.to)}, ${dayName(hit.start).toLowerCase() === 'today' ? 'today' : dt(hit.start)}` : 'Waiting for the first match';
}

// ---- map: a made-up town, drawn at the size it is shown ----
function drawMap(el) {
  const W = el.clientWidth, H = el.clientHeight; if (!W || !H) return; const o = JSON.parse(el.dataset.map), heat = o.heat ? totals(range(o.heat)).tr : null;
  const sites = o.all ? shown.sites || [] : heat ? [...new Set(heat.flatMap(t => [t.from, t.to]))].map(i => byId.get(i)).filter(Boolean) : (o.sites || []).map(i => byId.get(i)).filter(Boolean), rts = (o.routes || []).map(([a, b]) => D.route(byId.get(a), byId.get(b)));
  let pts = rts.flat().concat(sites.map(s => [s.x, s.y])); if (!pts.length || o.all) pts = [[0, 40], [1000, 620]];
  const mm = (i, f) => pts.reduce((m, p) => f(m, p[i]), pts[0][i]), x0 = mm(0, Math.min), x1 = mm(0, Math.max), y0 = mm(1, Math.min), y1 = mm(1, Math.max), px = o.all ? 20 : Math.min(70, W * .15), py = o.all ? 14 : Math.min(44, H * .2), k = Math.min((W - 2 * px) / Math.max(x1 - x0, 160), (H - 2 * py) / Math.max(y1 - y0, 90)), cx = (x0 + x1) / 2, cy = (y0 + y1) / 2;
  const X = x => +(W / 2 + (x - cx) * k).toFixed(1), Y = y => +(H / 2 + (y - cy) * k).toFixed(1), ln = p => 'M' + p.map(q => X(q[0]) + ' ' + Y(q[1])).join('L');
  const xs = [-1700, -1300, -900, -500, -200, ...D.VX, 1100, 1400, 1900, 2400], ys = [-700, -300, -40, ...D.HY, 700, 960, 1300]; let b = '';
  for (let i = 0; i < xs.length - 1; i++) for (let j = 0; j < ys.length - 1; j++) { if (X(xs[i]) > W || Y(ys[j]) > H || X(xs[i + 1]) < 0 || Y(ys[j + 1]) < 0) continue; b += `<rect x="${X(xs[i]) + 9}" y="${Y(ys[j]) + 9}" width="${Math.max(0, (xs[i + 1] - xs[i]) * k - 18).toFixed(1)}" height="${Math.max(0, (ys[j + 1] - ys[j]) * k - 18).toFixed(1)}" rx="7" fill="var(--${(i * 7 + j * 5) % 11 === 3 ? 'park' : 'block'})"/>`; }
  const rd = xs.map(x => `M${X(x)} -9V${H + 9}`).join('') + ys.map(y => `M-9 ${Y(y)}H${W + 9}`).join(''), sw = Math.max(6, Math.min(13, 15 * k)); b += `<path d="${rd}" stroke="var(--roade)" stroke-width="${sw + 3}"/><path d="${rd}" stroke="var(--road)" stroke-width="${sw}"/>`;
  if (heat && S.heat === 'roads') { // each stretch of road gets thicker the more often it was driven
    const m = new Map(), add = (a, c) => { const q = a[0] + ',' + a[1] + ',' + c[0] + ',' + c[1]; m.set(q, (m.get(q) || 0) + 1); }; const cuts = [...new Set([...D.VX, ...sites.map(s => s.x)])].sort((a, c) => a - c);
    heat.forEach(t => { const p = D.route(byId.get(t.from), byId.get(t.to)); for (let i = 1; i < p.length; i++) { const [a, c] = [p[i - 1], p[i]].sort((q, w) => q[0] - w[0] || q[1] - w[1]), inn = a[1] === c[1] ? cuts.filter(v => v > a[0] && v < c[0]).map(v => [v, a[1]]) : D.HY.filter(v => v > a[1] && v < c[1]).map(v => [a[0], v]), all = [a, ...inn, c]; for (let j = 1; j < all.length; j++) if (all[j - 1] + '' !== all[j] + '') add(all[j - 1], all[j]); } });
    const mx = Math.max(1, ...m.values()); [...m].sort((a, c) => a[1] - c[1]).forEach(([q, n]) => { const [ax, ay, bx, by] = q.split(',').map(Number), r = n / mx; b += `<path d="M${X(ax)} ${Y(ay)}L${X(bx)} ${Y(by)}" stroke="${r > .66 ? '#ff6d1a' : r > .25 ? '#0b4fb8' : '#6f9fe6'}" stroke-width="${(4 + 13 * Math.sqrt(r)).toFixed(1)}" stroke-linecap="round"><title>${n} drives</title></path>`; }); }
  rts.forEach(p => { if (p.length) b += `<path d="${ln(p)}" fill="none" stroke="#fff" stroke-width="11" stroke-linejoin="round" stroke-linecap="round"/><path d="${ln(p)}" fill="none" stroke="#0b4fb8" stroke-width="6.5" stroke-linejoin="round" stroke-linecap="round"/>`; });
  const visits = heat && groupBy(heat, t => t.to), vm = heat && Math.max(1, ...[...visits.values()].map(l => l.length));
  if ((o.all || heat) && sites.length > 60) { const c = new Map(); sites.forEach(s => { const q = Math.floor(s.x / 125) + ',' + s.y, e = c.get(q) || c.set(q, { n: 0, x: 0, y: s.y }).get(q); e.n++; e.x += s.x; }); if (!heat || S.heat === 'places') c.forEach(e => { b += `<circle cx="${X(e.x / e.n)}" cy="${Y(e.y)}" r="${Math.min(27, 15 + Math.sqrt(e.n))}" fill="#0b4fb8" stroke="#fff" stroke-width="3"/><text x="${X(e.x / e.n)}" y="${Y(e.y) + 5}" text-anchor="middle" style="fill:#fff;stroke:none">${e.n}</text>`; }); }
  else { const used = [], list = heat ? [...sites].sort((a, c) => (visits.get(c.id)?.length || 0) - (visits.get(a.id)?.length || 0)) : sites; list.forEach((s, i) => { const x = X(s.x), y = Y(s.y), n = heat && S.heat === 'places' ? visits.get(s.id)?.length || 0 : 0, r = n ? 8 + 16 * Math.sqrt(n / vm) : 9, label = o.all ? s.name : nm(s.id), w = Math.min(label.length * 7.6, 185), left = x + r + 8 + w > W && x > w, bx = left ? x - 14 - w : x + 14, ty = y - 9 < 14 ? y + 20 : y - r, hit = used.some(q => bx < q[1] && bx + w > q[0] && Math.abs(ty - q[2]) < 17); if (!hit) used.push([bx, bx + w, ty]);
    b += `<g ${o.all || heat ? `data-a="open" data-v="sites:${s.id}" role="button" aria-label="${esc(label)}"` : ''}><circle cx="${x}" cy="${y}" r="${r.toFixed(1)}" fill="${o.all || n || (o.routes && i === list.length - 1) ? '#ff6d1a' : '#16191d'}" stroke="#fff" stroke-width="3.5"/>${n > 1 ? `<text x="${x}" y="${y + 5}" text-anchor="middle" style="stroke:none;fill:#16191d;font-weight:700">${n}</text>` : ''}${hit ? '' : `<text x="${left ? x - r - 5 : x + r + 5}" y="${ty}" ${left ? 'text-anchor="end"' : ''}>${esc(label.slice(0, 24))}</text>`}</g>`; }); }
  if (o.live && rts.at(-1)?.length) { const p = rts.at(-1); let d = D.len(p) * Math.min(.97, S.live ? S.live.mi / S.live.total : .5), at = p[0]; for (let i = 1; i < p.length; i++) { const s = Math.hypot(p[i][0] - p[i - 1][0], p[i][1] - p[i - 1][1]); if (d <= s) { at = [p[i - 1][0] + (p[i][0] - p[i - 1][0]) * d / s, p[i - 1][1] + (p[i][1] - p[i - 1][1]) * d / s]; break; } d -= s; } b += `<circle cx="${X(at[0])}" cy="${Y(at[1])}" r="17" fill="#ff6d1a" opacity=".35"/><circle cx="${X(at[0])}" cy="${Y(at[1])}" r="10" fill="#ff6d1a" stroke="#fff" stroke-width="3.5"/>`; }
  el.innerHTML = `<svg viewBox="0 0 ${W} ${H}" role="img" aria-label="Sample map">${b}</svg><span class="tag">Sample map</span>`;
}
const map = (o, h) => `<div class="map" data-map="${esc(JSON.stringify(o))}" ${h ? `style="height:${h}"` : ''}></div>`;
const mapRO = new ResizeObserver(es => es.forEach(e => drawMap(e.target)));

// ---- small pieces ----
const B = (a, label, o = {}) => `<button class="b ${o.c || ''}" data-a="${a}" ${o.v !== undefined ? `data-v="${esc(o.v)}"` : ''} ${o.id ? `id="${o.id}"` : ''} ${o.dis ? 'disabled' : ''} ${o.al ? `aria-label="${esc(o.al)}" title="${esc(o.al)}"` : ''} ${o.on !== undefined ? `aria-pressed="${o.on}"` : ''}>${o.g ? g(o.g, 20) : ''}${label}</button>`;
const seg = (a, opts, val, label) => `<div class="seg" role="group" aria-label="${label}">${opts.map(([v, l]) => `<button data-a="${a}" data-v="${esc(v)}" aria-pressed="${String(v) === String(val)}">${l}</button>`).join('')}</div>`;
const chips = (a, opts, val, wrap = 1) => `<div class="chips" ${wrap ? 'style="flex-wrap:wrap"' : ''}>${opts.map(([v, l, i]) => `<button class="ch" data-a="${a}" data-v="${esc(v)}" aria-pressed="${String(v) === String(val)}">${i ? g(i, 18) : ''}${esc(l)}</button>`).join('')}</div>`;
const opts = (l, v) => l.map(([a, b]) => `<option value="${esc(a)}" ${String(a) === String(v) ? 'selected' : ''}>${esc(b)}</option>`).join('');
const F = (k, label, v, o = {}) => `<label class="f"><span>${label}</span>${o.ta ? `<textarea id="f-${k}" data-f="${k}" rows="${o.ta}" placeholder="${o.ph || ''}">${esc(v)}</textarea>` : o.opts ? `<select id="f-${k}" data-f="${k}" ${o.r ? 'data-r' : ''}>${opts(o.opts, v)}</select>` : `<input id="f-${k}" data-f="${k}" type="${o.t || 'text'}" ${o.t === 'number' ? 'step="any" min="0" inputmode="decimal"' : ''} value="${esc(v ?? '')}" placeholder="${o.ph || ''}" ${o.r ? 'data-r' : ''}>`}${o.hint ? `<small class="dim">${o.hint}</small>` : ''}</label>`;
const P = (k, label, id, ph) => `<div class="f"><span>${label}</span><button class="b" style="justify-content:flex-start" id="f-${k}" data-a="pickSite" data-v="${k}">${g('sites', 20)}<span class="el">${id ? esc(real(id)) : ph || 'Choose a site'}</span></button></div>`;
const chip = t => t.kind ? `<span class="k ${paid(t) ? 'business' : ''}">${esc(kName(t))}</span>` : `<span class="k sort">To sort</span>`;
const get = k => k.split('.').reduce((o, p) => o[p], S.set), put = (k, v) => { const p = k.split('.'), l = p.pop(); p.reduce((o, q) => o[q], S.set)[l] = v; };
const switchB = (k, label, on = get(k), a = 'tog') => `<button class="sw" role="switch" aria-checked="${!!on}" aria-label="${esc(label)}" data-a="${a}" data-v="${k}"></button>`;
const note = t => `<p class="note">${g('other', 18)}<span>${t}</span></p>`;
const empty = (h, p, btns) => `<div class="empty">${Icons.app(S.set.icon, 84, S.set.tint)}<h2>${h}</h2><p class="dim">${p}</p><div class="r wrap" style="justify-content:center">${btns}</div></div>`;
const kindPick = (a, val) => chips(a, S.kinds.map(k => [k.id, k.name]), val);

// ---- layout: the same named breakpoints as the other Fluid apps; the window decides, not the device ----
function layout() {
  const w = frame.clientWidth, h = frame.clientHeight, W = w / Math.max(1, S.ts * .72), hc = h < 360 ? 'tiny' : h < 540 ? 'short' : 'tall', nt = W < 840 && h / w >= 1.5, wc = W < 600 || nt ? 'compact' : W < 1000 ? 'medium' : W < 1600 ? 'expanded' : 'wide', land = w > h * 1.2;
  const nav = wc === 'compact' && !(hc !== 'tall' && land) ? 'tabs' : wc === 'compact' || wc === 'medium' ? 'rail' : 'sidebar', panes = W - { tabs: 0, rail: 84, sidebar: 240 }[nav] >= 820 ? 2 : 1, key = [wc, hc, nav, panes].join(), was = S.lay?.key; $('#dims').textContent = `${w} × ${h}`; S.lay = { wc, hc, nav, panes, key }; return was !== key;
}
const SIZES = { fit: ['Fit this window'], phone: ['Android phone', 412, 892], small: ['Small phone', 320, 640], land: ['Phone, sideways', 892, 412], fold: ['Foldable, open', 840, 900], tablet: ['Tablet', 1280, 800], laptop: ['Laptop (Windows, Linux)', 1440, 860], narrow: ['Narrow desktop window', 480, 860], short: ['Very short window', 1100, 330], wide: ['Ultrawide', 2200, 920], tv: ['Android TV', 960, 540] };
function fit(reset) {
  const [, w, h] = SIZES[S.frame], sw = stage.clientWidth, sh = stage.clientHeight; frame.classList.toggle('dev', !!w); if (!w) { frame.style.cssText = `width:${sw}px;height:${sh}px`; return; }
  if (reset) { frame.style.width = w + 'px'; frame.style.height = h + 'px'; } const k = Math.min(1, (sw - 32) / w, (sh - 32) / h); frame.style.transform = `scale(${k})`; frame.style.left = Math.max(16, (sw - w * k) / 2) + 'px'; frame.style.top = Math.max(16, (sh - h * k) / 2) + 'px';
}
