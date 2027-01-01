//! Places and the companies they belong to.

use crate::{db, util::*};
use rusqlite::{params, params_from_iter, types::Value as Sql, Connection};
use serde_json::{json, Value};

pub const COLS: &str = "p.id,p.num,p.name,p.type,p.addr,p.lat,p.lng,p.note,p.co,p.hide,p.skip,p.unknown,p.visits,p.last,c.name AS coName,c.code AS coCode";

pub fn get(c: &Connection, id: i64) -> Res<Option<Value>> {
    db::row(c, &format!("SELECT {COLS} FROM places p LEFT JOIN companies c ON c.id=p.co WHERE p.id=?"), [id])
}
pub fn like(q: &str) -> String {
    format!("%{}%", q.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_"))
}
fn filter(a: &Value) -> (String, Vec<Sql>) {
    let (mut w, mut p): (Vec<String>, Vec<Sql>) = (vec!["1".into()], vec![]);
    let q = s(a, "q");
    if !q.is_empty() {
        w.push("(p.name LIKE ? ESCAPE '\\' OR p.addr LIKE ? ESCAPE '\\' OR p.num LIKE ? ESCAPE '\\' OR c.name LIKE ? ESCAPE '\\')".into());
        p.extend(std::iter::repeat_n(Sql::from(like(q)), 4));
    }
    let f = &a["f"];
    match &f["co"] {
        Value::String(x) if x == "-" => w.push("p.co IS NULL".into()),
        _ => {
            if let Some(x) = i(f, "co") {
                w.push("p.co=?".into());
                p.push(x.into());
            }
        }
    }
    if !s(f, "type").is_empty() {
        w.push("p.type=?".into());
        p.push(s(f, "type").to_string().into());
    }
    match s(f, "show") {
        "skip" => w.push("p.skip=1".into()),
        "hide" => w.push("p.hide=1".into()),
        "unknown" => w.push("p.unknown=1".into()),
        _ => {}
    }
    if b(a, "known") {
        w.push("p.unknown=0".into());
    }
    (w.join(" AND "), p)
}
/// Places grouped by company: unnamed ones first, then by company name, then the ones used most.
pub fn list(c: &Connection, a: &Value) -> Res<Value> {
    let (w, mut p) = filter(a);
    let total: i64 = db::one(c, &format!("SELECT count(*) FROM places p LEFT JOIN companies c ON c.id=p.co WHERE {w}"), params_from_iter(p.clone()))?;
    p.push(i(a, "limit").unwrap_or(60).into());
    p.push(i(a, "offset").unwrap_or(0).into());
    let l = db::rows(
        c,
        &format!("SELECT {COLS} FROM places p LEFT JOIN companies c ON c.id=p.co WHERE {w} ORDER BY p.unknown DESC, c.name IS NULL, c.name COLLATE NOCASE, c.id, p.visits DESC, p.name COLLATE NOCASE, p.id LIMIT ? OFFSET ?"),
        params_from_iter(p),
    )?;
    Ok(json!({"rows": l, "total": total}))
}
pub fn companies(c: &Connection) -> Res<Vec<Value>> {
    db::rows(c, "SELECT c.id,c.name,c.code,c.acct,c.park,(SELECT count(*) FROM places p WHERE p.co=c.id) AS n FROM companies c ORDER BY c.id", [])
}

/// Three letters from a name: "Kiln Health" -> "KIL".
pub fn code(name: &str) -> String {
    let t: String = name.chars().filter(|c| c.is_alphabetic()).take(3).flat_map(char::to_uppercase).collect();
    if t.is_empty() {
        "PLC".into()
    } else {
        t
    }
}
/// Finds a company by name, or makes it with its own short code.
pub fn company_for(c: &Connection, name: &str) -> Res<Option<i64>> {
    let name = name.trim();
    if name.is_empty() {
        return Ok(None);
    }
    if let Ok(id) = db::one::<i64, _>(c, "SELECT id FROM companies WHERE name=? COLLATE NOCASE", [name]) {
        return Ok(Some(id));
    }
    let base = code(name);
    let (mut k, mut j) = (base.clone(), 1);
    while db::one::<i64, _>(c, "SELECT count(*) FROM companies WHERE code=?", [&k])? > 0 {
        j += 1;
        k = format!("{}{j}", base.chars().take(2).collect::<String>());
    }
    c.execute("INSERT INTO companies(name,code) VALUES(?,?)", [name, &k]).map_err(e)?;
    Ok(Some(c.last_insert_rowid()))
}
/// The next free number from the company's code, or from the place's own name: KIL-01, KIL-02.
pub fn new_num(c: &Connection, name: &str, co: Option<i64>) -> Res<String> {
    let k = co.and_then(|x| db::one::<String, _>(c, "SELECT code FROM companies WHERE id=?", [x]).ok()).unwrap_or_else(|| code(name));
    let key = format!("seq_{k}");
    let mut j: i64 = db::meta(c, &key).and_then(|v| v.parse().ok()).unwrap_or(0);
    loop {
        j += 1;
        let v = format!("{k}-{j:02}");
        if db::one::<i64, _>(c, "SELECT count(*) FROM places WHERE num=?", [&v])? == 0 {
            db::set_meta(c, &key, &j.to_string())?;
            return Ok(v);
        }
    }
}
fn num_or_new(c: &Connection, want: &str, name: &str, co: Option<i64>, me: i64) -> Res<String> {
    let w = want.trim().to_uppercase();
    if !w.is_empty() && db::one::<i64, _>(c, "SELECT count(*) FROM places WHERE num=? AND id<>?", params![w, me])? == 0 {
        return Ok(w);
    }
    new_num(c, name, co)
}

/// The place someone means when they type a name, an address or a place number.
pub fn find(c: &Connection, t: &str) -> Res<Option<i64>> {
    let t = t.trim();
    if t.is_empty() {
        return Ok(None);
    }
    Ok(db::one(
        c,
        "SELECT id FROM places WHERE unknown=0 AND (name=?1 COLLATE NOCASE OR addr=?1 COLLATE NOCASE OR num=?1 COLLATE NOCASE) ORDER BY name=?1 COLLATE NOCASE DESC, visits DESC LIMIT 1",
        [t],
    )
    .ok())
}
/// Finds the place, or saves a new one. `at` holds the coordinates when they are known.
pub fn place_for(c: &Connection, t: &str, at: &Value) -> Res<i64> {
    if let Some(id) = find(c, t)? {
        return Ok(id);
    }
    let addr = if n(at, "lat").is_some() || t.chars().any(|c| c.is_ascii_digit()) { t } else { "" };
    insert(c, &json!({"name": t, "addr": addr, "lat": at["lat"], "lng": at["lng"]}))
}
/// Coordinates only count when both are there and on Earth.
fn coords(a: &Value) -> (Option<f64>, Option<f64>) {
    match (n(a, "lat"), n(a, "lng")) {
        (Some(x), Some(y)) if x.abs() <= 90.0 && y.abs() <= 180.0 && (x, y) != (0.0, 0.0) => (Some(x), Some(y)),
        _ => (None, None),
    }
}
pub fn insert(c: &Connection, a: &Value) -> Res<i64> {
    let name = if s(a, "name").is_empty() { s(a, "addr") } else { s(a, "name") };
    if name.is_empty() {
        return Err("Give this place a name or an address".into());
    }
    let co = match i(a, "co") {
        Some(x) => Some(x),
        None => company_for(c, s(a, "coName"))?,
    };
    let num = num_or_new(c, s(a, "num"), name, co, -1)?;
    let (lat, lng) = coords(a);
    let ty = if s(a, "type").is_empty() { "Other" } else { s(a, "type") };
    c.prepare_cached("INSERT INTO places(num,name,type,addr,lat,lng,note,co,hide,skip,unknown,last) VALUES(?,?,?,?,?,?,?,?,?,?,?,?)")
        .map_err(e)?
        .execute(params![num, name, ty, s(a, "addr"), lat, lng, s(a, "note"), co, b(a, "hide"), b(a, "skip"), b(a, "unknown"), i(a, "last").unwrap_or(0)])
        .map_err(e)?;
    Ok(c.last_insert_rowid())
}
/// Saves the "Change this place" form. Returns the id.
pub fn save(c: &Connection, a: &Value) -> Res<i64> {
    let Some(id) = i(a, "id") else { return insert(c, a) };
    let old = get(c, id)?.ok_or("This place is gone")?;
    let name = if s(a, "name").is_empty() { s(a, "addr") } else { s(a, "name") };
    if name.is_empty() {
        return Err("Give this place a name or an address".into());
    }
    let co = company_for(c, s(a, "coName"))?;
    // A place found by GPS keeps its exact spot unless a different address was picked from the list.
    let (lat, lng) = match coords(a) {
        (Some(x), y) => (Some(x), y),
        _ if s(a, "addr") == s(&old, "addr") || b(&old, "unknown") || i(&old, "unknown") == Some(1) => (n(&old, "lat"), n(&old, "lng")),
        _ => (None, None),
    };
    let num = if i(&old, "unknown") == Some(1) && s(a, "num").is_empty() || i(&old, "co") != co && s(a, "num") == s(&old, "num") { String::new() } else { s(a, "num").to_string() };
    let num = num_or_new(c, &num, name, co, id)?;
    c.execute(
        "UPDATE places SET num=?,name=?,type=?,addr=?,lat=?,lng=?,note=?,co=?,hide=?,skip=?,unknown=0 WHERE id=?",
        params![num, name, s(a, "type"), s(a, "addr"), lat, lng, s(a, "note"), co, b(a, "hide"), b(a, "skip"), id],
    )
    .map_err(e)?;
    if i(&old, "unknown") == Some(1) {
        crate::trips::guess_at(c, id)?;
    }
    Ok(id)
}
/// The saved place closest to a spot, when it is near enough to be the same one.
pub fn near(c: &Connection, lat: f64, lng: f64, within: f64) -> Res<Option<(i64, f64)>> {
    let dy = within / 111_000.0;
    let dx = dy / lat.to_radians().cos().abs().max(0.05);
    let mut q = c.prepare_cached("SELECT id,lat,lng FROM places WHERE lat BETWEEN ? AND ? AND lng BETWEEN ? AND ?").map_err(e)?;
    let l: Vec<(i64, f64, f64)> = q.query_map(params![lat - dy, lat + dy, lng - dx, lng + dx], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).map_err(e)?.collect::<Result<_, _>>().map_err(e)?;
    Ok(l.into_iter().map(|(id, a, o)| (id, meters((lat, lng), (a, o)))).filter(|x| x.1 <= within).min_by(|a, b| a.1.total_cmp(&b.1)))
}

/// The list under a place or company box.
pub fn suggest(c: &Connection, a: &Value) -> Res<Value> {
    let q = like(s(a, "q"));
    let l = if s(a, "what") == "cos" {
        db::rows(c, "SELECT name, code AS hint FROM companies WHERE name LIKE ?1 ESCAPE '\\' OR code LIKE ?1 ESCAPE '\\' ORDER BY name COLLATE NOCASE LIMIT 31", [q])?
    } else {
        db::rows(c, "SELECT name, num||CASE WHEN addr='' THEN '' ELSE ', '||addr END AS hint FROM places WHERE unknown=0 AND (name LIKE ?1 ESCAPE '\\' OR addr LIKE ?1 ESCAPE '\\' OR num LIKE ?1 ESCAPE '\\') ORDER BY visits DESC, name COLLATE NOCASE LIMIT 31", [q])?
    };
    Ok(json!(l))
}

pub fn save_company(c: &Connection, a: &Value) -> Res<()> {
    let id = i(a, "id").ok_or("Missing company")?;
    let name = s(a, "name");
    if name.is_empty() {
        return Err("A company needs a name".into());
    }
    let k = if s(a, "code").is_empty() { code(name) } else { s(a, "code").to_uppercase() };
    c.execute("UPDATE companies SET name=?,code=?,acct=?,park=? WHERE id=?", params![name, k, s(a, "acct"), a["park"].as_bool().unwrap_or(true), id]).map_err(e)?;
    Ok(())
}
