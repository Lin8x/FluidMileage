// Flat map math: fits routes into a box, in the same projection as OpenStreetMap pictures.
export type LL = [number, number]; // latitude, longitude
export interface Route { path: LL[]; n: number; exact: boolean; a: { name: string; at: LL }; b: { name: string; at: LL } }
export interface View { z: number; x: (p: LL) => number; y: (p: LL) => number; tiles: { k: string; z: number; x: number; y: number; px: number; py: number; s: number }[] }

const wx = (lng: number) => (lng + 180) / 360;
const wy = (lat: number) => { const s = Math.sin((Math.max(-85, Math.min(85, lat)) * Math.PI) / 180); return 0.5 - Math.log((1 + s) / (1 - s)) / (4 * Math.PI); };

/** "41.5,-93.6;41.6,-93.7" -> points. Joined drives keep one line per piece. */
export const unpack = (t: string): LL[] => t.split(/[;\n]/).filter(Boolean).map((p) => p.split(",").map(Number) as LL).filter((p) => isFinite(p[0]) && isFinite(p[1]));

export function fit(points: LL[], w: number, h: number): View | null {
  if (!points.length || w < 20 || h < 20) return null;
  const xs = points.map((p) => wx(p[1])), ys = points.map((p) => wy(p[0]));
  const x0 = Math.min(...xs), x1 = Math.max(...xs), y0 = Math.min(...ys), y1 = Math.max(...ys);
  const pad = Math.min(90, w / 4), k = Math.min((w - pad) / Math.max(x1 - x0, 1e-5), (h - Math.min(80, h / 3)) / Math.max(y1 - y0, 1e-5)); // pixels for the whole world
  const cx = (x0 + x1) / 2, cy = (y0 + y1) / 2, X = (v: number) => w / 2 + (v - cx) * k, Y = (v: number) => h / 2 + 5 + (v - cy) * k;
  const z = Math.max(2, Math.min(17, Math.round(Math.log2(k / 256)))), n = 2 ** z, s = k / n, tiles = [];
  for (let i = Math.floor((cx - w / 2 / k) * n); i <= Math.floor((cx + w / 2 / k) * n); i++)
    for (let j = Math.max(0, Math.floor((cy - h / 2 / k) * n - 1)); j <= Math.min(n - 1, Math.floor((cy + h / 2 / k) * n)); j++) tiles.push({ k: `${z}/${i}/${j}`, z, x: ((i % n) + n) % n, y: j, px: X(i / n), py: Y(j / n), s });
  return { z, x: (p) => +X(wx(p[1])).toFixed(1), y: (p) => +Y(wy(p[0])).toFixed(1), tiles };
}
/** Puts each name above or below its dot, and leaves out names that would cover another. */
export function labels(l: { name: string; x: number; y: number }[], w: number, h: number) {
  const boxes: [number, number, number][] = [], out: { name: string; x: number; y: number }[] = [];
  for (const p of l) {
    const tw = p.name.length * 7.6, x = Math.max(6, Math.min(w - tw - 6, p.x - tw / 2));
    const y = [p.y - 13, p.y + 24].find((y) => y > 14 && y < h - 5 && !boxes.some((b) => x < b[0] + b[2] && x + tw > b[0] && Math.abs(y - b[1]) < 17));
    if (y === undefined) continue;
    boxes.push([x, y, tw]);
    out.push({ name: p.name, x, y });
  }
  return out;
}
