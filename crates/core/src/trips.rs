//! Single drives: adding, changing, joining, and guessing miles.

use crate::{db, places, util::*};
use rusqlite::{params, Connection};
use serde_json::{json, Value};

pub const COLS: &str = "t.id,t.num,t.start,t.dur,t.day,t.hm,t.pfrom,t.pto,t.kind,t.mi,t.gps,t.src,t.edited,t.off,t.okh,t.car,t.purpose,t.ticket,t.parking,t.tolls,t.pcur,t.odo1,t.odo2,t.made,t.sent,t.why,t.gk,t.pay,t.cost,t.co,
 f.name AS fromName,f.hide AS fromHide,f.unknown AS fromUnknown,f.num AS fromNum,f.type AS fromType,f.addr AS fromAddr,f.co AS fromCo,p.name AS toName,p.hide AS toHide,p.unknown AS toUnknown,p.num AS toNum,p.type AS toType,p.addr AS toAddr,p.co AS toCo,
 c.name AS coName,c.code AS coCode,ifnull(c.park,1) AS park";
pub const JOIN: &str = "trips t LEFT JOIN places f ON f.id=t.pfrom LEFT JOIN places p ON p.id=t.pto LEFT JOIN companies c ON c.id=t.co";

pub fn day(c: &Connection, day: &str) -> Res<Vec<Value>> {
    db::rows(c, &format!("SELECT {COLS} FROM {JOIN} WHERE t.day=? ORDER BY t.start,t.id"), [day])
}
pub fn get(c: &Connection, id: i64) -> Res<Value> {
    let mut t = db::row(c, &format!("SELECT {COLS},t.hist,t.path,f.lat AS fromLat,f.lng AS fromLng,p.lat AS toLat,p.lng AS toLng FROM {JOIN} WHERE t.id=?"), [id])?.ok_or("This drive is gone")?;
    t["hist"] = serde_json::from_str(s(&t, "hist")).unwrap_or(json!([]));
    t["prev"] = before(c, &t)?.map(|p| p["id"].clone()).unwrap_or(Value::Null);
    Ok(t)
}
/// The drive just before this one on the same day, when it ended where this one began.
fn before(c: &Connection, t: &Value) -> Res<Option<Value>> {
    let p = db::row(
        c,
        "SELECT id,num,start,dur,pfrom,pto,mi,gps,parking,tolls,pcur,ticket,purpose,path,sent FROM trips WHERE day=? AND start<? ORDER BY start DESC LIMIT 1",
        params![s(t, "day"), i(t, "start")],
    )?;
    Ok(p.filter(|p| p["pto"] == t["pfrom"]))
}
pub fn next_num(c: &Connection) -> Res<String> {
    let k: i64 = db::meta(c, "seq_drive").and_then(|v| v.parse().ok()).unwrap_or(0) + 1;
    db::set_meta(c, "seq_drive", &k.to_string())?;
    Ok(format!("D-{k:04}"))
}

fn kind_for(ty: &str) -> Option<&'static str> {
    Some(match ty {
        "Client" => "client",
        "Job site" => "job",
        "Supplier" | "Warehouse" => "delivery",
        "Office" => "office",
        _ => return None,
    })
}
/// What a drive was probably for. None means we have to ask.
pub fn guess(c: &Connection, from: i64, to: i64) -> Res<Option<String>> {
    // The same trip as last time is for the same reason.
    if let Ok(k) = db::one::<String, _>(c, "SELECT kind FROM trips WHERE pfrom=? AND pto=? AND kind IS NOT NULL ORDER BY start DESC LIMIT 1", [from, to]) {
        return Ok(Some(k));
    }
    let ty = |id: i64| db::row(c, "SELECT type,unknown FROM places WHERE id=?", [id]);
    let (Some(f), Some(t)) = (ty(from)?, ty(to)?) else { return Ok(None) };
    if i(&f, "unknown") == Some(1) || i(&t, "unknown") == Some(1) {
        return Ok(None);
    }
    let (f, t) = (s(&f, "type"), s(&t, "type"));
    if matches!((f, t), ("Home", "Office") | ("Office", "Home")) {
        return Ok(Some("commute".into()));
    }
    Ok(kind_for(t).or(if t == "Home" { kind_for(f) } else { None }).map(String::from))
}
/// After a place gets its name, sorts the drives that were waiting for it.
pub fn guess_at(c: &Connection, place: i64) -> Res<()> {
    for t in db::rows(c, "SELECT id,pfrom,pto FROM trips WHERE kind IS NULL AND (pfrom=?1 OR pto=?1)", [place])? {
        if let Some(k) = guess(c, i(&t, "pfrom").unwrap_or(0), i(&t, "pto").unwrap_or(0))? {
            c.execute("UPDATE trips SET kind=? WHERE id=?", params![k, i(&t, "id")]).map_err(e)?;
        }
    }
    Ok(())
}

/// Distance between two places: from an earlier drive when there is one, otherwise a rough guess from the map.
pub fn miles_between(c: &Connection, a: &Value) -> Res<Value> {
    let side = |k: &str, at: &str| -> Res<(Option<i64>, Option<(f64, f64)>, Value)> {
        let id = places::find(c, s(a, k))?;
        let p = match id {
            Some(x) => places::get(c, x)?.unwrap_or_default(),
            None => json!({"addr": s(a, k), "lat": a[at]["lat"], "lng": a[at]["lng"]}),
        };
        Ok((id, n(&p, "lat").zip(n(&p, "lng")), p))
    };
    let (f, t) = (side("from", "fromAt")?, side("to", "toAt")?);
    let mut o = json!({"mi": null, "how": null, "kind": null, "from": f.2, "to": t.2});
    if let (Some(x), Some(y)) = (f.0, t.0) {
        if x == y {
            return Ok(o);
        }
        o["kind"] = json!(guess(c, x, y)?);
        if let Ok(mi) = db::one::<f64, _>(c, "SELECT mi FROM trips WHERE (pfrom=?1 AND pto=?2) OR (pfrom=?2 AND pto=?1) ORDER BY src='auto' DESC, pfrom=?1 DESC, start DESC LIMIT 1", [x, y]) {
            o["mi"] = json!(mi);
            o["how"] = json!("past");
            return Ok(o);
        }
    }
    if let (Some(x), Some(y)) = (f.1, t.1) {
        let mi = meters(x, y) / M_MI * 1.3; // roads are about 30% longer than a straight line
        if mi >= 0.05 {
            o["mi"] = json!(round(mi, 1).max(0.1));
            o["how"] = json!("rough");
        }
    }
    Ok(o)
}

pub struct New<'a> {
    pub start: i64,
    pub dur: i64,
    pub from: i64,
    pub to: i64,
    pub kind: Option<String>,
    pub mi: f64,
    pub src: &'a str,
    pub path: &'a str,
    pub more: &'a Value,
}
pub fn insert(c: &Connection, t: New) -> Res<i64> {
    let (day, hm, dow) = local(t.start);
    let m = t.more;
    let cur = if s(m, "pcur").is_empty() { "USD" } else { s(m, "pcur") };
    c.prepare_cached("INSERT INTO trips(num,start,dur,day,hm,dow,pfrom,pto,kind,mi,gps,src,off,okh,car,purpose,ticket,parking,tolls,pcur,odo1,odo2,made,path) VALUES(?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)")
        .map_err(e)?
        .execute(params![
            next_num(c)?, t.start, t.dur, day, hm, dow, t.from, t.to, t.kind, t.mi, t.mi, t.src, b(m, "off"), b(m, "okh"), if s(m, "car") == "2" { "2" } else { "1" }, s(m, "purpose"), s(m, "ticket"),
            n(m, "parking").unwrap_or(0.0).max(0.0), n(m, "tolls").unwrap_or(0.0).max(0.0), cur, n(m, "odo1"), n(m, "odo2"), now_ms(), t.path
        ])
        .map_err(e)?;
    let id = c.last_insert_rowid();
    c.prepare_cached("UPDATE places SET visits=visits+1,last=max(last,?) WHERE id=?").map_err(e)?.execute(params![t.start, t.to]).map_err(e)?;
    Ok(id)
}

fn units(set: &Value) -> (f64, &'static str) {
    if s(set, "units") == "km" {
        (MI_KM, "km")
    } else {
        (1.0, "miles")
    }
}
/// Saves the drive form. Miles arrive in the person's own unit. Returns the days that changed.
pub fn save(c: &Connection, set: &Value, a: &Value) -> Res<(String, String)> {
    let (k, unit) = units(set);
    let start = to_ms(s(a, "date"), if s(a, "time").is_empty() { "09:00" } else { s(a, "time") })?;
    let odo = n(a, "o1").zip(n(a, "o2")).filter(|(x, y)| y > x && b(set, "odo"));
    let id = i(a, "id");
    let typed = if id.is_none() { odo.map(|(x, y)| y - x).or(n(a, "dist")) } else { n(a, "dist") }.filter(|x| *x > 0.0 && *x < 100_000.0).ok_or("Type how far you drove")?;
    if s(a, "from").is_empty() || s(a, "to").is_empty() {
        return Err("Fill in where you started and where you went".into());
    }
    let (from, to) = (places::place_for(c, s(a, "from"), &a["fromAt"])?, places::place_for(c, s(a, "to"), &a["toAt"])?);
    let kind = Some(s(a, "kind").to_string()).filter(|x| !x.is_empty());
    let more = json!({"off": !a["cnt"].as_bool().unwrap_or(true), "okh": a["cnt"].as_bool().unwrap_or(true), "car": s(a, "car"), "purpose": s(a, "purpose"), "ticket": s(a, "ticket"),
        "parking": n(a, "parking"), "tolls": n(a, "tolls"), "pcur": s(a, "pcur"), "odo1": odo.map(|o| o.0 / k), "odo2": odo.map(|o| o.1 / k)});
    let (new_day, hm, dow) = local(start);
    let Some(id) = id else {
        let mi = typed / k;
        let dur = (mi / 27.0 * 60.0 + 3.0).round() as i64;
        let src = if odo.is_some() { "odometer" } else { "manual" };
        insert(c, New { start, dur, from, to, kind: kind.clone(), mi, src, path: "", more: &more })?;
        if b(a, "back") {
            let mut m = more.clone();
            for x in ["parking", "tolls", "odo1", "odo2"] {
                m[x] = Value::Null;
            }
            insert(c, New { start: start + dur * 60_000, dur, from: to, to: from, kind, mi, src: "manual", path: "", more: &m })?;
        }
        return Ok((new_day.clone(), new_day));
    };
    let t = get(c, id)?;
    if !t["sent"].is_null() && b(set, "lock") && !b(a, "unlocked") {
        return Err("You sent this drive, so it is locked.".into());
    }
    let (old_mi, gps) = (n(&t, "mi").unwrap_or(0.0), n(&t, "gps").unwrap_or(0.0));
    let same = |m: f64| (round(m * k, 1) - typed).abs() < 0.04;
    let mi = if same(old_mi) {
        old_mi
    } else if same(gps) {
        gps
    } else {
        typed / k
    };
    let mut h: Vec<Value> = t["hist"].as_array().cloned().unwrap_or_default();
    let mut w = |what: &str, x: &str, y: &str| {
        if x != y {
            let z = |v: &str| if v.is_empty() { "empty".to_string() } else { v.to_string() };
            h.push(json!([now_ms(), format!("{what}: {} to {}", z(x), z(y))]));
        }
    };
    let names = crate::recalc::kind_names(set);
    let name = |id: i64| db::one::<String, _>(c, "SELECT name FROM places WHERE id=?", [id]).unwrap_or_default();
    let d = |m: f64| format!("{} {unit}", group(m * k, 1));
    w("Distance", &d(old_mi), &d(mi));
    w("From", s(&t, "fromName"), &name(from));
    w("To", s(&t, "toName"), &name(to));
    w("Reason", names.get(s(&t, "kind")).map_or("", |x| x), kind.as_deref().and_then(|x| names.get(x)).map_or("", |x| x));
    w("Ticket", s(&t, "ticket"), s(a, "ticket"));
    w("Day", s(&t, "day"), &new_day);
    w("Time", s(&t, "hm"), &hm);
    w("Note", s(&t, "purpose"), s(a, "purpose"));
    w("Car", if s(&t, "car") == "2" { "second car" } else { "first car" }, if s(a, "car") == "2" { "second car" } else { "first car" });
    for (x, y) in [("parking", "Parking"), ("tolls", "Tolls")] {
        w(y, &group(n(&t, x).unwrap_or(0.0), 2), &group(n(a, x).unwrap_or(0.0), 2));
    }
    w("Counted", if i(&t, "off") == Some(1) { "no" } else { "yes" }, if b(&more, "off") { "no" } else { "yes" });
    // A drive outside work hours stays just that, unless the person counts it by hand.
    let off = b(&more, "off") && (s(&t, "why") != "late" || i(&t, "off") == Some(1));
    // Only an answer given by hand overrides the work hours rule.
    let okh = i(&t, "okh") == Some(1) || (s(&t, "why") == "late" && !b(&more, "off"));
    c.execute(
        "UPDATE trips SET start=?,day=?,hm=?,dow=?,pfrom=?,pto=?,kind=?,mi=?,edited=?,off=?,okh=?,car=?,purpose=?,ticket=?,parking=?,tolls=?,pcur=?,odo1=ifnull(?,odo1),odo2=ifnull(?,odo2),hist=? WHERE id=?",
        params![
            start, new_day, hm, dow, from, to, kind, mi, (mi - gps).abs() > 1e-9, off, okh, if s(&more, "car") == "2" { "2" } else { "1" }, s(&more, "purpose"), s(&more, "ticket"),
            n(&more, "parking").unwrap_or(0.0).max(0.0), n(&more, "tolls").unwrap_or(0.0).max(0.0), if s(&more, "pcur").is_empty() { s(&t, "pcur") } else { s(&more, "pcur") }, n(&more, "odo1"), n(&more, "odo2"), Value::Array(h).to_string(), id
        ],
    )
    .map_err(e)?;
    let old = s(&t, "day").to_string();
    Ok(if old < new_day { (old, new_day) } else { (new_day, old) })
}

/// Makes one drive out of this one and the one just before it, for a short stop like getting gas.
pub fn join(c: &Connection, set: &Value, id: i64) -> Res<String> {
    let t = get(c, id)?;
    let p = before(c, &t)?.ok_or("There is no drive before this one")?;
    if b(set, "lock") && (!p["sent"].is_null() || !t["sent"].is_null()) {
        return Err("You sent this drive, so it is locked.".into());
    }
    let p = get(c, i(&p, "id").unwrap_or(0))?;
    let f = |v: &Value, k: &str| n(v, k).unwrap_or(0.0);
    let fx = crate::money::fx_load(db::meta(c, "fx").as_deref());
    let cost = |k: &str| f(&t, k) + crate::money::convert(&fx, f(&p, k), s(&p, "pcur"), s(&t, "pcur")).unwrap_or(f(&p, k));
    let (ps, ts) = (i(&p, "start").unwrap_or(0), i(&t, "start").unwrap_or(0));
    let mut h = t["hist"].as_array().cloned().unwrap_or_default();
    let (k, unit) = units(set);
    h.push(json!([now_ms(), format!("Joined with {}: {} to {}, {} {unit}", s(&p, "num"), s(&p, "fromName"), s(&p, "toName"), group(f(&p, "mi") * k, 1))]));
    let pick = |k: &str| if s(&t, k).is_empty() { s(&p, k).to_string() } else { s(&t, k).to_string() };
    let path = [s(&p, "path"), s(&t, "path")].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join("\n");
    c.execute("DELETE FROM trips WHERE id=?", [i(&p, "id")]).map_err(e)?;
    c.execute(
        "UPDATE trips SET start=?,day=?,hm=?,dow=?,dur=?,pfrom=?,mi=?,gps=?,parking=?,tolls=?,ticket=?,purpose=?,edited=1,hist=?,path=? WHERE id=?",
        params![
            ps,
            s(&p, "day"),
            s(&p, "hm"),
            local(ps).2,
            (ts - ps) / 60_000 + i(&t, "dur").unwrap_or(0),
            i(&p, "pfrom"),
            f(&t, "mi") + f(&p, "mi"),
            f(&t, "gps") + f(&p, "gps"),
            cost("parking"),
            cost("tolls"),
            pick("ticket"),
            pick("purpose"),
            Value::Array(h).to_string(),
            path,
            id
        ],
    )
    .map_err(e)?;
    Ok(s(&p, "day").to_string())
}
