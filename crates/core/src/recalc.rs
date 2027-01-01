//! Decides which drives count, why the others do not, and what each one is worth.

use crate::{db, money, util::*};
use rusqlite::{params, Connection};
use serde_json::{json, Value};
use std::collections::HashMap;

pub fn default_settings() -> Value {
    json!({
        "units": "mi", "cur": "USD", "rate": "us", "own": 0.7, "pay": false, "costs": false,
        "toWork": false, "toHome": false, "auto": true, "theme": "system", "odo": false, "streets": false,
        "needT": false, "lock": true, "keep": 0, "wh": false, "wa": "07:00", "wb": "18:00", "wd": "week",
        "fold": true, "hide": true, "unc": false, "h24": false, "ready": false,
        "rem": {"often": "month", "day": 5, "mday": "end", "time": "19:00", "also": {}},
        "me": {"n": "", "e": "", "c1": "", "c2": ""},
        "kinds": [
            {"id": "client", "name": "Client visit", "pay": true}, {"id": "job", "name": "Job site", "pay": true},
            {"id": "delivery", "name": "Pickup or delivery", "pay": true}, {"id": "office", "name": "Office", "pay": true},
            {"id": "commute", "name": "Home and work", "pay": false}, {"id": "personal", "name": "Personal", "pay": false}
        ]
    })
}
pub fn settings(c: &Connection) -> Value {
    let mut d = default_settings();
    if let Some(Value::Object(o)) = db::meta(c, "settings").and_then(|t| serde_json::from_str(&t).ok()) {
        for (k, v) in o {
            d[k] = v;
        }
    }
    d
}

/// A drive between home and work keeps one of these names, so each direction can be counted or not.
pub fn group_key(kind: Option<&str>, from_type: &str) -> String {
    match kind {
        Some("commute") if from_type == "Home" => "toWork",
        Some("commute") => "toHome",
        Some(k) => k,
        None => "",
    }
    .into()
}
/// Names of kinds of drives, with the two commute directions.
pub fn kind_names(set: &Value) -> HashMap<String, String> {
    let mut m: HashMap<String, String> = set["kinds"].as_array().into_iter().flatten().map(|k| (s(k, "id").to_string(), s(k, "name").to_string())).collect();
    m.insert("toWork".into(), "Home to work".into());
    m.insert("toHome".into(), "Work to home".into());
    m.insert(String::new(), "Not sorted yet".into());
    m
}
fn kind_pays(set: &Value, gk: &str) -> bool {
    match gk {
        "toWork" | "toHome" => b(set, gk),
        _ => set["kinds"].as_array().into_iter().flatten().any(|k| s(k, "id") == gk && b(k, "pay")),
    }
}
fn outside_hours(set: &Value, hm: &str, dow: i64) -> bool {
    let (a, z) = (s(set, "wa"), s(set, "wb"));
    (s(set, "wd") == "week" && (dow == 0 || dow == 6)) || if a <= z { hm < a || hm >= z } else { hm < a && hm >= z }
}

/// First and last day of the tax years that hold these days, so yearly limits stay right.
fn years(set: &Value, days: Option<(&str, &str)>) -> (String, String) {
    let Some((a, z)) = days else { return ("0000".into(), "9999".into()) };
    let start = money::rate(s(set, "rate")).filter(|r| r.cap > 0.0).map(|r| r.year);
    let Some(md) = start else { return (a.into(), z.into()) };
    let year = |d: &str| d[..4].parse::<i32>().unwrap_or(0) - i32::from(&d[5..] < md);
    (format!("{:04}-{md}", year(a)), format!("{:04}-{md}", year(z) + 1))
}

struct T {
    id: i64,
    day: String,
    hm: String,
    dow: i64,
    kind: Option<String>,
    off: bool,
    okh: bool,
    auto: bool,
    mi: f64,
    paid: f64,
    pcur: String,
    ft: String,
    skip: bool,
    cof: Option<i64>,
    cot: Option<i64>,
    old: (String, String, f64, f64, Option<i64>),
}

/// Works out the drives again. `days` limits it to the years around a change; None does all of them.
pub fn run(c: &Connection, days: Option<(&str, &str)>) -> Res<()> {
    let set = settings(c);
    let (a, z) = years(&set, days);
    let fx = money::fx_load(db::meta(c, "fx").as_deref());
    let cur = s(&set, "cur").to_string();
    let (pay, costs, wh) = (b(&set, "pay"), b(&set, "costs"), b(&set, "wh"));
    let own = n(&set, "own").unwrap_or(0.0);
    let km_units = s(&set, "units") == "km";
    let rate = money::rate(s(&set, "rate"));
    let no_park: Vec<i64> = {
        let mut q = c.prepare_cached("SELECT id FROM companies WHERE park=0").map_err(e)?;
        let r = q.query_map([], |r| r.get(0)).map_err(e)?.collect::<Result<_, _>>().map_err(e)?;
        r
    };
    let l: Vec<T> = {
        let mut q = c
            .prepare_cached(
                "SELECT t.id,t.day,t.hm,t.dow,t.kind,t.off,t.okh,t.src='auto',t.mi,t.parking+t.tolls,t.pcur,ifnull(f.type,''),ifnull(f.skip,0)|ifnull(p.skip,0),f.co,p.co,t.why,t.gk,t.pay,t.cost,t.co
                 FROM trips t LEFT JOIN places f ON f.id=t.pfrom LEFT JOIN places p ON p.id=t.pto WHERE t.day>=? AND t.day<=? ORDER BY t.day,t.start,t.id",
            )
            .map_err(e)?;
        let r = q
            .query_map([&a, &z], |r| {
                Ok(T {
                    id: r.get(0)?,
                    day: r.get(1)?,
                    hm: r.get(2)?,
                    dow: r.get(3)?,
                    kind: r.get(4)?,
                    off: r.get(5)?,
                    okh: r.get(6)?,
                    auto: r.get(7)?,
                    mi: r.get(8)?,
                    paid: r.get(9)?,
                    pcur: r.get(10)?,
                    ft: r.get(11)?,
                    skip: r.get(12)?,
                    cof: r.get(13)?,
                    cot: r.get(14)?,
                    old: (r.get(15)?, r.get(16)?, r.get(17)?, r.get(18)?, r.get(19)?),
                })
            })
            .map_err(e)?
            .collect::<Result<_, _>>()
            .map_err(e)?;
        r
    };
    let mut up = c.prepare_cached("UPDATE trips SET why=?,gk=?,pay=?,cost=?,co=? WHERE id=?").map_err(e)?;
    let (mut year, mut used) = (String::new(), 0.0);
    for t in l {
        let gk = group_key(t.kind.as_deref(), &t.ft);
        let why = if t.kind.is_none() {
            "ask".to_string()
        } else if t.off {
            "off".into()
        } else if !kind_pays(&set, &gk) {
            format!("kind:{gk}")
        } else if wh && t.auto && !t.okh && outside_hours(&set, &t.hm, t.dow) {
            "late".into()
        } else if t.skip {
            "place".into()
        } else {
            String::new()
        };
        let mut worth = 0.0;
        if pay && why.is_empty() {
            if let Some(r) = &rate {
                let d = if r.km { t.mi * MI_KM } else { t.mi };
                let (_, r1, r2) = *money::step(r, &t.day);
                let first = if r.cap > 0.0 {
                    let y = years(&set, Some((&t.day, &t.day))).0;
                    if y != year {
                        (year, used) = (y, 0.0);
                    }
                    let f = (r.cap - used).clamp(0.0, d);
                    used += d;
                    f
                } else {
                    d
                };
                worth = money::convert(&fx, first * r1 + (d - first) * r2, r.cur, &cur).unwrap_or(0.0);
            } else {
                worth = own * if km_units { t.mi * MI_KM } else { t.mi };
            }
        }
        let co = t.cot.or(t.cof);
        let cost = if costs && why.is_empty() && t.paid > 0.0 && !co.is_some_and(|x| no_park.contains(&x)) { money::convert(&fx, t.paid, &t.pcur, &cur).unwrap_or(0.0) } else { 0.0 };
        let new = (why, gk, round(worth, 4), round(cost, 4), co);
        if new != t.old {
            up.execute(params![new.0, new.1, new.2, new.3, new.4, t.id]).map_err(e)?;
        }
    }
    Ok(())
}
