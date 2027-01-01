//! Turns a stream of location points into drives.
//!
//! The phone's tracking service only saves raw points. Everything that decides what a drive is
//! lives here, so it can be tested without a phone.

use crate::{db, places, trips, util::*};
use rusqlite::{params, Connection};
use serde_json::{json, Value};

/// Standing still this long ends a drive.
const STOP_MS: i64 = 4 * 60_000;
/// Anything inside this circle counts as standing still.
const STILL_M: f64 = 90.0;
/// 15 mph: faster than people run or jog, so it is a vehicle.
const DRIVE_MS: f64 = 6.7;
/// Faster than this on average is a plane, not a car.
const PLANE_MS: f64 = 75.0;
const MIN_M: f64 = 400.0;

#[derive(Clone, Copy, Debug)]
pub struct P {
    pub t: i64,
    pub lat: f64,
    pub lng: f64,
    pub acc: f64,
    pub speed: f64,
}
impl P {
    fn at(&self) -> (f64, f64) {
        (self.lat, self.lng)
    }
}
#[derive(Debug)]
pub struct Drive {
    pub a: P,
    pub b: P,
    pub m: f64,
    pub path: Vec<(f64, f64)>,
}

/// Splits points into finished drives. The last one is open while the car may still be moving.
pub fn split(l: &[P], now: i64) -> (Vec<Drive>, Option<Drive>) {
    // Drop poor fixes and single jumps no car can make.
    let mut pts: Vec<P> = vec![];
    for p in l.iter().filter(|p| p.acc <= 75.0) {
        if let Some(q) = pts.last() {
            let (d, dt) = (meters(q.at(), p.at()), (p.t - q.t) as f64 / 1000.0);
            if dt <= 0.0 || (d / dt > 90.0 && dt < 30.0) {
                continue;
            }
        }
        pts.push(*p);
    }
    let (mut done, mut open) = (vec![], None);
    let mut i0 = 0;
    while i0 < pts.len() {
        // Where the car last stood before it left.
        let mut s0 = i0;
        let mut j = i0 + 1;
        while j < pts.len() && meters(pts[s0].at(), pts[j].at()) <= STILL_M {
            if pts[j].speed < 1.5 {
                s0 = j;
            }
            j += 1;
        }
        if j >= pts.len() {
            break;
        }
        // Follow it until it stands still, or the points stop for a while.
        let (mut still, mut end, mut k) = (s0, None, s0 + 1);
        while k < pts.len() {
            let gap = pts[k].t - pts[k - 1].t;
            let hop = meters(pts[k - 1].at(), pts[k].at());
            // A tunnel or a closed app: keep going only if the car clearly kept driving.
            if gap > STOP_MS && hop / (gap as f64 / 1000.0) < 4.0 || gap > 30 * 60_000 {
                end = Some((if meters(pts[still].at(), pts[k - 1].at()) <= STILL_M { still } else { k - 1 }, k));
                break;
            }
            if meters(pts[still].at(), pts[k].at()) > STILL_M {
                still = k;
            } else if pts[k].t - pts[still].t >= STOP_MS {
                end = Some((still, k));
                break;
            }
            k += 1;
        }
        let last = pts.len() - 1;
        let (z, next, over) = match end {
            Some((z, n)) => (z, n, true),
            None if now - pts[last].t > STOP_MS + 60_000 || now - pts[still].t > STOP_MS + 60_000 && meters(pts[still].at(), pts[last].at()) <= STILL_M => (still.max(s0 + 1), pts.len(), true),
            None => (last, pts.len(), false),
        };
        if let Some(d) = measure(&pts[s0..=z.max(s0)]) {
            if over {
                done.push(d);
            } else {
                open = Some(d);
            }
        }
        i0 = if over { next.max(s0 + 1) } else { pts.len() };
    }
    (done, open)
}
/// The length of a path, or None when it was a walk, a plane, or nothing at all.
fn measure(l: &[P]) -> Option<Drive> {
    let (a, b) = (*l.first()?, *l.last()?);
    let (mut m, mut from, mut fast, mut path) = (0.0, a, 0, vec![a.at()]);
    for p in &l[1..] {
        let d = meters(from.at(), p.at());
        let v = d / ((p.t - from.t) as f64 / 1000.0).max(0.1);
        // Small wiggles are GPS noise, not driving.
        if d < (p.acc * 0.5).max(10.0) && p.t != b.t {
            continue;
        }
        m += d;
        if p.speed.max(v) >= DRIVE_MS {
            fast += 1;
        }
        from = *p;
        path.push(p.at());
    }
    let secs = (b.t - a.t) as f64 / 1000.0;
    (m >= MIN_M && fast >= 2 && secs > 30.0 && m / secs < PLANE_MS).then(|| Drive { a, b, m, path: simplify(&path, 12.0) })
}
/// Keeps only the points that change the shape of a path (Douglas-Peucker).
fn simplify(l: &[(f64, f64)], tol: f64) -> Vec<(f64, f64)> {
    if l.len() < 3 {
        return l.to_vec();
    }
    let kx = l[0].0.to_radians().cos() * 111_320.0;
    let xy = |p: (f64, f64)| ((p.1 - l[0].1) * kx, (p.0 - l[0].0) * 110_574.0);
    let mut keep = vec![false; l.len()];
    keep[0] = true;
    keep[l.len() - 1] = true;
    let mut todo = vec![(0, l.len() - 1)];
    while let Some((a, b)) = todo.pop() {
        let (p, q) = (xy(l[a]), xy(l[b]));
        let (dx, dy) = (q.0 - p.0, q.1 - p.1);
        let len2 = dx * dx + dy * dy;
        let (mut far, mut at) = (tol, 0);
        for (i, r) in l.iter().enumerate().take(b).skip(a + 1) {
            let r = xy(*r);
            let u = if len2 == 0.0 { 0.0 } else { (((r.0 - p.0) * dx + (r.1 - p.1) * dy) / len2).clamp(0.0, 1.0) };
            let d = (r.0 - p.0 - u * dx).hypot(r.1 - p.1 - u * dy);
            if d > far {
                (far, at) = (d, i);
            }
        }
        if at > 0 {
            keep[at] = true;
            todo.extend([(a, at), (at, b)]);
        }
    }
    l.iter().zip(keep).filter(|x| x.1).map(|x| *x.0).collect()
}
/// "41.58680,-93.62500;..." with five decimals, about one meter.
fn pack(l: &[(f64, f64)]) -> String {
    l.iter().map(|p| format!("{:.5},{:.5}", p.0, p.1)).collect::<Vec<_>>().join(";")
}

fn stop(c: &Connection, p: P, when: i64) -> Res<i64> {
    if let Some((id, _)) = places::near(c, p.lat, p.lng, 150.0)? {
        return Ok(id);
    }
    places::insert(c, &json!({"name": "New place", "lat": round(p.lat, 6), "lng": round(p.lng, 6), "unknown": true, "last": when}))
}
/// Saves one finished drive. Returns false when it was already saved.
fn keep(c: &Connection, d: &Drive) -> Res<bool> {
    let dup: i64 = db::one(c, "SELECT count(*) FROM trips WHERE src='auto' AND abs(start-?)<60000", [d.a.t])?;
    if dup > 0 {
        return Ok(false);
    }
    // GPS often wakes up a little after the car leaves. Start where the last drive ended when that is close.
    let last = db::row(c, "SELECT t.pto,p.lat,p.lng FROM trips t JOIN places p ON p.id=t.pto WHERE t.start<? AND t.start>? ORDER BY t.start DESC LIMIT 1", params![d.a.t, d.a.t - 7 * DAY_MS])?;
    let (mut m, mut path, mut from) = (d.m, d.path.clone(), None);
    if let Some((x, lat, lng)) = last.as_ref().and_then(|l| Some((i(l, "pto")?, n(l, "lat")?, n(l, "lng")?))) {
        let gap = meters((lat, lng), d.a.at());
        if gap <= 800.0 {
            from = Some(x);
            if gap > 150.0 {
                m += gap * 1.3;
                path.insert(0, (lat, lng));
            }
        }
    }
    let from = match from {
        Some(x) => x,
        None => stop(c, d.a, d.a.t)?,
    };
    let to = stop(c, d.b, d.b.t)?;
    if from == to && m < 1600.0 {
        return Ok(false); // moved the car around the block
    }
    let kind = trips::guess(c, from, to)?;
    let dur = ((d.b.t - d.a.t) as f64 / 60_000.0).round().max(1.0) as i64;
    trips::insert(c, trips::New { start: d.a.t, dur, from, to, kind, mi: m / M_MI, src: "auto", path: &pack(&path), more: &json!({"pcur": crate::recalc::settings(c)["cur"]}) })?;
    Ok(true)
}
/// Takes new points, saves finished drives, and says what is going on right now.
pub fn ingest(c: &Connection, a: &Value, now: i64) -> Res<Value> {
    {
        let mut q = c.prepare_cached("INSERT OR IGNORE INTO points(t,lat,lng,acc,speed) VALUES(?,?,?,?,?)").map_err(e)?;
        for p in a["points"].as_array().into_iter().flatten() {
            let f = |k: usize| p[k].as_f64().filter(|x| x.is_finite());
            if let (Some(t), Some(x), Some(y)) = (f(0), f(1), f(2)) {
                if x.abs() <= 90.0 && y.abs() <= 180.0 && t > 0.0 && t as i64 <= now + 60_000 {
                    q.execute(params![t as i64, x, y, f(3).unwrap_or(30.0), f(4).unwrap_or(0.0)]).map_err(e)?;
                }
            }
        }
    }
    let l: Vec<P> = {
        let mut q = c.prepare_cached("SELECT t,lat,lng,acc,speed FROM points ORDER BY t").map_err(e)?;
        let r = q.query_map([], |r| Ok(P { t: r.get(0)?, lat: r.get(1)?, lng: r.get(2)?, acc: r.get(3)?, speed: r.get(4)? })).map_err(e)?.collect::<Result<_, _>>().map_err(e)?;
        r
    };
    if l.is_empty() {
        return Ok(json!({"saved": 0, "live": null}));
    }
    // "Stop this drive" ends it now instead of waiting for the car to stand still.
    let (done, open) = split(&l, if b(a, "stop") { now + STOP_MS * 3 } else { now });
    let (mut saved, mut days): (i64, Vec<String>) = (0, vec![]);
    for d in &done {
        if keep(c, d)? {
            saved += 1;
            days.push(local(d.a.t).0);
        }
    }
    // Points of finished drives are not needed any more; the drive keeps its own simple path.
    let cut = match (&open, done.last()) {
        (Some(o), _) => o.a.t,
        (None, Some(d)) => d.b.t,
        (None, None) => now - 30 * 60_000,
    };
    c.execute("DELETE FROM points WHERE t<?", [cut]).map_err(e)?;
    let live = match open {
        Some(d) => {
            let at = places::near(c, d.a.lat, d.a.lng, 300.0)?.map(|x| x.0);
            let p = at.and_then(|x| places::get(c, x).ok().flatten());
            json!({"start": d.a.t, "hm": local(d.a.t).1, "mi": d.m / M_MI, "fromName": p.as_ref().map(|p| p["name"].clone()), "fromHide": p.as_ref().map(|p| p["hide"].clone()), "fromUnknown": p.as_ref().map(|p| p["unknown"].clone())})
        }
        None => Value::Null,
    };
    days.sort();
    Ok(json!({"saved": saved, "live": live, "from": days.first(), "to": days.last()}))
}

#[cfg(test)]
mod tests {
    use super::*;
    const T0: i64 = 1_780_000_000_000;
    /// Drives east at a steady speed, one point every 5 seconds, with a little GPS noise.
    fn go(l: &mut Vec<P>, lat: f64, lng: &mut f64, t: &mut i64, secs: i64, mps: f64) {
        for k in 0..secs / 5 {
            *t += 5000;
            *lng += mps * 5.0 / (111_320.0 * lat.to_radians().cos());
            let w = if k % 2 == 0 { 0.00003 } else { -0.00003 };
            l.push(P { t: *t, lat: lat + w, lng: *lng + w, acc: 8.0, speed: mps });
        }
    }
    fn trip(parts: &[(i64, f64)]) -> (Vec<P>, i64) {
        let (mut l, mut lng, mut t) = (vec![], -93.6, T0);
        for (s, v) in parts {
            go(&mut l, 41.6, &mut lng, &mut t, *s, *v);
        }
        (l, t)
    }

    #[test]
    fn two_drives_with_a_stop_between() {
        let (l, t) = trip(&[(60, 0.0), (600, 15.0), (900, 0.0), (300, 20.0), (600, 0.0)]);
        let (d, o) = split(&l, t);
        assert!(o.is_none());
        assert_eq!(d.len(), 2);
        assert!((d[0].m - 9000.0).abs() < 200.0, "{}", d[0].m);
        assert!((d[1].m - 6000.0).abs() < 200.0, "{}", d[1].m);
        assert!((d[0].b.t - d[0].a.t) / 1000 < 700);
        assert!(d[0].path.len() < 10);
    }
    #[test]
    fn a_red_light_does_not_end_a_drive() {
        let (l, t) = trip(&[(300, 15.0), (150, 0.0), (300, 15.0), (600, 0.0)]);
        assert_eq!(split(&l, t).0.len(), 1);
    }
    #[test]
    fn walking_and_flying_are_not_drives() {
        for v in [1.4, 3.0, 230.0] {
            let (l, t) = trip(&[(1800, v), (600, 0.0)]);
            let (d, o) = split(&l, t);
            assert!(d.is_empty() && o.is_none(), "{v}");
        }
    }
    #[test]
    fn still_driving_is_open_until_the_points_stop() {
        let (l, t) = trip(&[(600, 15.0)]);
        let (d, o) = split(&l, t);
        assert!(d.is_empty());
        assert!(o.unwrap().m > 8500.0);
        assert_eq!(split(&l, t + 10 * 60_000).0.len(), 1);
    }
    #[test]
    fn a_tunnel_keeps_one_drive() {
        let (mut l, mut lng, mut t) = (vec![], -93.6, T0);
        go(&mut l, 41.6, &mut lng, &mut t, 300, 20.0);
        t += 300_000;
        lng += 20.0 * 300.0 / (111_320.0 * 41.6f64.to_radians().cos());
        go(&mut l, 41.6, &mut lng, &mut t, 300, 20.0);
        go(&mut l, 41.6, &mut lng, &mut t, 600, 0.0);
        let d = split(&l, t).0;
        assert_eq!(d.len(), 1);
        assert!((d[0].m - 18_000.0).abs() < 400.0, "{}", d[0].m);
    }
    #[test]
    fn points_arriving_in_pieces_make_the_same_drives() {
        let c = db::open(":memory:", "").unwrap();
        let (l, t) = trip(&[(60, 0.0), (600, 15.0), (900, 0.0), (300, 20.0), (600, 0.0)]);
        let mut live = 0;
        for w in l.chunks(40) {
            let v: Vec<Value> = w.iter().map(|p| json!([p.t, p.lat, p.lng, p.acc, p.speed])).collect();
            let r = ingest(&c, &json!({"points": v}), w[w.len() - 1].t).unwrap();
            live += i64::from(!r["live"].is_null());
        }
        ingest(&c, &json!({}), t + 3_600_000).unwrap();
        let r = db::rows(&c, "SELECT mi,pfrom,pto,kind FROM trips ORDER BY start", []).unwrap();
        assert!(live > 3);
        assert_eq!(r.len(), 2, "{r:?}");
        assert!((n(&r[0], "mi").unwrap() * M_MI - 9000.0).abs() < 300.0);
        assert_eq!(r[0]["pto"], r[1]["pfrom"]);
        assert!(r[0]["kind"].is_null());
        assert_eq!(db::one::<i64, _>(&c, "SELECT count(*) FROM places WHERE unknown=1", []).unwrap(), 3);
    }
}
