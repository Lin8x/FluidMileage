//! Totals for a range of days: counted or not, grouped by reason or company, down to each repeated trip.

use crate::{db, places, trips, util::*};
use rusqlite::{params_from_iter, types::Value as Sql, Connection};
use serde_json::{json, Value};

/// Turns a scope into SQL. A scope says which drives a screen, a copy or a file is about:
/// `{day}` or `{a, b, f: {q, co, kind, how, cnt}, group, key, not, from, to, all}`.
pub fn scope(a: &Value, counted: bool) -> (String, Vec<Sql>) {
    let (mut w, mut p): (Vec<String>, Vec<Sql>) = (vec![], vec![]);
    let mut add = |sql: &str, v: Sql| {
        w.push(sql.into());
        p.push(v);
    };
    let (x, y) = if s(a, "day").is_empty() { (s(a, "a"), s(a, "b")) } else { (s(a, "day"), s(a, "day")) };
    add("t.day>=?", x.to_string().into());
    add("t.day<=?", if y.is_empty() { "9999".to_string() } else { y.to_string() }.into());
    let f = &a["f"];
    if let Some(x) = i(f, "co") {
        add("t.co=?", x.into());
    }
    if let Some(x) = i(a, "from") {
        add("t.pfrom=?", x.into());
    }
    if let Some(x) = i(a, "to") {
        add("t.pto=?", x.into());
    }
    match s(f, "kind") {
        "" => {}
        "?" => add("t.kind IS ?", Sql::Null),
        k => add("t.kind=?", k.to_string().into()),
    }
    match s(f, "how") {
        "" => {}
        "edited" => add("t.edited=?", 1.into()),
        k => add("t.src=?", k.to_string().into()),
    }
    if let Some(k) = a["key"].as_str() {
        if b(a, "not") {
            add("t.why=?", k.to_string().into());
        } else if s(a, "group") == "co" {
            add("ifnull(t.co,0)=?", k.parse::<i64>().unwrap_or(0).into());
        } else {
            add("t.gk=?", k.to_string().into());
        }
    }
    let q = s(f, "q");
    if !q.is_empty() {
        let l = Sql::from(places::like(q));
        w.push("(t.num LIKE ? ESCAPE '\\' OR t.ticket LIKE ? ESCAPE '\\' OR t.purpose LIKE ? ESCAPE '\\' OR t.pfrom IN (SELECT id FROM places WHERE name LIKE ? ESCAPE '\\' OR num LIKE ? ESCAPE '\\') OR t.pto IN (SELECT id FROM places WHERE name LIKE ? ESCAPE '\\' OR num LIKE ? ESCAPE '\\') OR t.co IN (SELECT id FROM companies WHERE name LIKE ? ESCAPE '\\'))".into());
        p.extend(std::iter::repeat_n(l, 8));
    }
    match s(f, "cnt") {
        "yes" => w.push("t.why=''".into()),
        "no" => w.push("t.why<>''".into()),
        "nt" => w.push("t.why='' AND t.ticket=''".into()),
        _ => {}
    }
    if counted && !b(a, "not") && !b(a, "all") {
        w.push("t.why=''".into());
    }
    (w.join(" AND "), p)
}

const SUM: &str = "count(*) AS n, ifnull(sum(t.mi),0) AS mi, ifnull(sum(t.pay),0) AS pay, ifnull(sum(t.cost),0) AS cost";

pub fn totals(c: &Connection, a: &Value) -> Res<Value> {
    let (w, p) = scope(a, false);
    let all = db::row(
        c,
        &format!("SELECT count(*) AS n, ifnull(sum(t.why=''),0) AS counted, ifnull(sum(CASE WHEN t.why='' THEN t.mi END),0) AS mi, ifnull(sum(t.pay),0) AS pay, ifnull(sum(t.cost),0) AS cost,
            ifnull(sum(t.why='' AND t.sent IS NOT NULL),0) AS sent, ifnull(sum(t.why='ask'),0) AS ask, ifnull(sum(t.why='' AND t.ticket=''),0) AS noTicket, min(CASE WHEN t.why='ask' THEN t.day END) AS askDay FROM trips t WHERE {w}"),
        params_from_iter(p.clone()),
    )?
    .unwrap_or_default();
    let key = if s(a, "group") == "co" { "ifnull(t.co,0)" } else { "t.gk" };
    let yes = db::rows(
        c,
        &format!("SELECT CAST({key} AS TEXT) AS key, max(c.name) AS label, {SUM} FROM trips t LEFT JOIN companies c ON c.id=t.co WHERE {w} AND t.why='' GROUP BY {key} ORDER BY mi DESC"),
        params_from_iter(p.clone()),
    )?;
    let no = db::rows(c, &format!("SELECT t.why AS key, {SUM} FROM trips t WHERE {w} AND t.why NOT IN ('','ask') GROUP BY t.why ORDER BY n DESC"), params_from_iter(p.clone()))?;
    // Extra costs are not part of any drive, so a filter leaves them out.
    let plain = a["f"].as_object().is_none_or(|f| f.values().all(|v| v.is_null() || v == ""));
    let costs = if plain { db::rows(c, "SELECT id,day,cat,amt,cur,note FROM costs WHERE day>=? AND day<=? ORDER BY day DESC,id DESC LIMIT 200", [s(a, "a"), s(a, "b")])? } else { vec![] };
    Ok(json!({"all": all, "yes": yes, "no": no, "costs": costs}))
}
/// Repeated trips inside a group, the most driven first.
pub fn pairs(c: &Connection, a: &Value) -> Res<Value> {
    let (w, mut p) = scope(a, true);
    let total: i64 = db::one(c, &format!("SELECT count(*) FROM (SELECT 1 FROM trips t WHERE {w} GROUP BY t.pfrom,t.pto)"), params_from_iter(p.clone()))?;
    p.push(i(a, "limit").unwrap_or(25).into());
    let l = db::rows(
        c,
        &format!("SELECT g.*, f.name AS fromName, f.hide AS fromHide, f.unknown AS fromUnknown, p.name AS toName, p.hide AS toHide, p.unknown AS toUnknown, t.day, t.hm, t.num, t.src, t.edited, t.ticket, t.sent
            FROM (SELECT t.pfrom, t.pto, max(t.id) AS id, {SUM} FROM trips t WHERE {w} GROUP BY t.pfrom,t.pto ORDER BY n DESC, mi DESC LIMIT ?) g
            JOIN trips t ON t.id=g.id LEFT JOIN places f ON f.id=g.pfrom LEFT JOIN places p ON p.id=g.pto ORDER BY g.n DESC, g.mi DESC"),
        params_from_iter(p),
    )?;
    Ok(json!({"rows": l, "total": total}))
}
/// Single drives of a scope, newest first.
pub fn drives(c: &Connection, a: &Value) -> Res<Value> {
    let (w, mut p) = scope(a, true);
    let total: i64 = db::one(c, &format!("SELECT count(*) FROM trips t WHERE {w}"), params_from_iter(p.clone()))?;
    p.push(i(a, "limit").unwrap_or(40).into());
    p.push(i(a, "offset").unwrap_or(0).into());
    let l = db::rows(c, &format!("SELECT {} FROM {} WHERE {w} ORDER BY t.start DESC,t.id DESC LIMIT ? OFFSET ?", trips::COLS, trips::JOIN), params_from_iter(p))?;
    Ok(json!({"rows": l, "total": total}))
}
/// The 60 most driven routes, for the map.
pub fn routes(c: &Connection, a: &Value) -> Res<Value> {
    let (w, p) = scope(a, false);
    Ok(json!(db::rows(
        c,
        &format!("SELECT g.n, f.id AS fromId, f.name AS fromName, f.hide AS fromHide, f.lat AS fromLat, f.lng AS fromLng, p.id AS toId, p.name AS toName, p.hide AS toHide, p.lat AS toLat, p.lng AS toLng,
            (SELECT path FROM trips x WHERE ((x.pfrom=g.x AND x.pto=g.y) OR (x.pfrom=g.y AND x.pto=g.x)) AND x.path<>'' ORDER BY x.start DESC LIMIT 1) AS path
            FROM (SELECT min(t.pfrom,t.pto) AS x, max(t.pfrom,t.pto) AS y, count(*) AS n FROM trips t WHERE {w} GROUP BY 1,2 ORDER BY n DESC LIMIT 60) g JOIN places f ON f.id=g.x JOIN places p ON p.id=g.y"),
        params_from_iter(p)
    )?))
}
/// Marks counted drives as sent. Returns how many.
pub fn mark_sent(c: &Connection, a: &Value) -> Res<usize> {
    let (w, mut p) = scope(a, true);
    p.insert(0, now_ms().into());
    c.execute(&format!("UPDATE trips SET sent=? WHERE id IN (SELECT t.id FROM trips t WHERE {w} AND t.why='' AND t.sent IS NULL)"), params_from_iter(p)).map_err(e)
}
/// Days with drives between two days, and the longest recent day for the dial.
pub fn days(c: &Connection, a: &Value) -> Res<Value> {
    let l = db::rows(c, "SELECT day, count(*) AS n FROM trips WHERE day>=? AND day<=? GROUP BY day", [s(a, "a"), s(a, "b")])?;
    Ok(json!(l.into_iter().map(|r| (s(&r, "day").to_string(), r["n"].clone())).collect::<serde_json::Map<_, _>>()))
}
pub fn top_day(c: &Connection, today: &str) -> Res<f64> {
    db::one(c, "SELECT ifnull(max(m),0) FROM (SELECT sum(mi) AS m FROM trips WHERE day>=? AND day<=? AND why='' GROUP BY day)", [add_days(today, -60)?, today.to_string()])
}
/// What the reminders need to know about drives that were not sent yet.
pub fn unsent(c: &Connection) -> Res<Value> {
    Ok(db::row(c, "SELECT count(*) AS n, ifnull(sum(mi),0) AS mi, ifnull(sum(pay+cost),0) AS amount, min(day) AS oldest, (SELECT count(*) FROM trips WHERE why='ask') AS ask, (SELECT max(mi) FROM trips WHERE why='' AND sent IS NULL AND day=(SELECT max(day) FROM trips)) AS far, (SELECT count(*) FROM places WHERE unknown=1) AS fresh, (SELECT max(day) FROM trips) AS lastDay, (SELECT max(made) FROM trips WHERE parking+tolls>0) AS cost FROM trips WHERE why='' AND sent IS NULL", [])?.unwrap_or_default())
}
