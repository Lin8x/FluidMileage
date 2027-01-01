//! Reads pasted text and files from other apps: spreadsheets, CSV, JSON, KML, GPX, GeoJSON and plain lists.

use crate::{places, trips, util::*};
use rusqlite::Connection;
use serde_json::{json, Map, Value};
use std::collections::HashSet;

const MAX_ROWS: usize = 100_000;
const BAD: &str = "We could not read that. Try copying it again.";

type Names = &'static [(&'static str, &'static [&'static str])];
const PLACES: Names = &[
    ("name", &["name", "site", "title", "label", "location", "customer", "place", "site name", "location name"]),
    ("addr", &["address", "street", "addr", "full address", "street address"]),
    ("city", &["city", "town"]),
    ("type", &["type", "category", "kind"]),
    ("lat", &["lat", "latitude", "y"]),
    ("lng", &["lng", "lon", "long", "longitude", "x"]),
    ("coName", &["company", "client", "account", "owner"]),
    ("num", &["number", "place number", "site number", "code", "id"]),
    ("note", &["note", "notes", "description", "comment", "desc"]),
];
const TRIPS: Names = &[
    ("date", &["date", "day", "start date", "start", "trip date"]),
    ("time", &["time", "start time"]),
    ("from", &["from", "origin", "start location", "start address", "from address"]),
    ("to", &["to", "destination", "end location", "end address", "to address"]),
    ("dist", &["distance", "miles", "mi", "km", "kilometers", "kilometres", "mileage"]),
    ("purpose", &["purpose", "what for", "notes", "note", "description"]),
    ("parking", &["parking", "parking cost"]),
    ("tolls", &["tolls", "toll"]),
    ("ticket", &["ticket", "ticket number", "job number", "project", "project number"]),
];

struct Grid {
    cols: Vec<String>,
    rows: Vec<Vec<String>>,
}
fn from_objects(l: Vec<Map<String, Value>>) -> Grid {
    let mut cols: Vec<String> = vec![];
    for o in &l {
        for k in o.keys() {
            if !cols.contains(k) {
                cols.push(k.clone());
            }
        }
    }
    let rows = l
        .iter()
        .map(|o| {
            cols.iter()
                .map(|c| match o.get(c) {
                    Some(Value::String(t)) => t.trim().into(),
                    None | Some(Value::Null) => String::new(),
                    Some(v) => v.to_string(),
                })
                .collect()
        })
        .collect();
    Grid { cols, rows }
}
fn split(text: &str, d: u8) -> Vec<Vec<String>> {
    csv::ReaderBuilder::new()
        .delimiter(d)
        .has_headers(false)
        .flexible(true)
        .trim(csv::Trim::All)
        .from_reader(text.as_bytes())
        .records()
        .flatten()
        .map(|r| r.iter().map(String::from).collect::<Vec<_>>())
        .filter(|r| r.iter().any(|c| !c.is_empty()))
        .take(MAX_ROWS + 1)
        .collect()
}
fn with_header(mut g: Vec<Vec<String>>, names: Names, plain: &[&str]) -> Grid {
    let known = |c: &String| names.iter().any(|(_, l)| l.contains(&clean(c).as_str()));
    let head = g.first().is_some_and(|r| r.iter().any(known));
    let w = g.iter().map(Vec::len).max().unwrap_or(0);
    let mut cols = if head { g.remove(0) } else { plain.iter().map(|x| x.to_string()).collect() };
    cols.resize(w.max(cols.len()), String::new());
    for r in &mut g {
        r.resize(cols.len(), String::new());
    }
    Grid { cols, rows: g }
}
/// "Distance (km)" -> "distance"
fn clean(c: &str) -> String {
    c.split('(').next().unwrap_or(c).trim().trim_start_matches('\u{feff}').to_lowercase().replace('_', " ")
}

/// Coordinates like "41.5, -93.6", or inside a map link.
fn spot(t: &str) -> Option<(f64, f64)> {
    let ok = |a: f64, o: f64| (a.abs() <= 90.0 && o.abs() <= 180.0).then_some((a, o));
    let num = |x: &str| x.trim().parse::<f64>().ok().filter(|_| x.contains('.'));
    if let Some((a, o)) = t.split_once(',').or_else(|| t.trim().split_once(' ')) {
        if let (Some(a), Some(o)) = (num(a), num(o)) {
            return ok(a, o);
        }
    }
    if !t.contains("://") {
        return None;
    }
    for p in t.split(['@', '=', '/', '&']) {
        let mut q = p.split([',', '?']);
        if let (Some(a), Some(o)) = (q.next().and_then(num), q.next().and_then(num)) {
            return ok(a, o);
        }
    }
    None
}
fn lines(text: &str) -> Grid {
    let mut l = vec![];
    for t in text.lines().map(str::trim).filter(|t| !t.is_empty()) {
        let mut o = Map::new();
        if let Some((a, n)) = spot(t) {
            o.insert("lat".into(), json!(a));
            o.insert("lng".into(), json!(n));
        } else if let Some((n, a)) = t.split_once(": ").or_else(|| t.split_once(" | ")).or_else(|| t.split_once(" \u{2013} ")) {
            o.insert("name".into(), json!(n));
            o.insert("address".into(), json!(a));
        } else {
            o.insert("address".into(), json!(t));
        }
        l.push(o);
    }
    from_objects(l)
}
/// Places in KML and GPX files.
fn map_xml(text: &str) -> Res<Grid> {
    use quick_xml::{events::Event, Reader};
    let mut r = Reader::from_str(text);
    let (mut l, mut cur, mut tag, mut buf): (Vec<Map<String, Value>>, Option<Map<String, Value>>, String, String) = (vec![], None, String::new(), String::new());
    loop {
        match r.read_event().map_err(|_| BAD)? {
            Event::Start(x) | Event::Empty(x) => {
                tag = x.local_name().as_ref().to_string();
                buf.clear();
                if tag == "Placemark" || tag == "wpt" {
                    let mut o = Map::new();
                    for a in x.attributes().flatten() {
                        let v = a.value.to_string();
                        match a.key.as_ref() {
                            "lat" => o.insert("lat".into(), json!(v)),
                            "lon" => o.insert("lng".into(), json!(v)),
                            _ => None,
                        };
                    }
                    cur = Some(o);
                }
            }
            Event::Text(t) => buf += &t,
            Event::GeneralRef(t) => {
                buf += match t.as_ref() {
                    "amp" => "&",
                    "lt" => "<",
                    "gt" => ">",
                    "quot" => "\"",
                    "apos" => "'",
                    _ => "",
                }
            }
            Event::CData(t) => buf += &t,
            Event::End(x) => {
                let end = x.local_name().as_ref().to_string();
                if let Some(o) = &mut cur {
                    let v = buf.trim().to_string();
                    match end.as_str() {
                        "name" | "address" => drop(o.insert(end.clone(), json!(v))),
                        "description" | "desc" => drop(o.insert("note".into(), json!(v))),
                        "coordinates" => {
                            let mut q = v.split(',');
                            if let (Some(n), Some(a)) = (q.next(), q.next()) {
                                o.insert("lng".into(), json!(n.trim()));
                                o.insert("lat".into(), json!(a.trim()));
                            }
                        }
                        _ => {}
                    }
                }
                if end == "Placemark" || end == "wpt" {
                    l.extend(cur.take());
                }
                if end == tag {
                    buf.clear();
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    if l.is_empty() {
        return Err("No places found in this file.".into());
    }
    Ok(from_objects(l))
}
fn json_grid(text: &str) -> Res<Grid> {
    let v: Value = serde_json::from_str(text).map_err(|_| BAD)?;
    let obj = |l: &Vec<Value>| l.iter().filter_map(|x| x.as_object().cloned()).collect::<Vec<_>>();
    if s(&v, "type") == "FeatureCollection" || s(&v, "type") == "Feature" {
        let one = vec![v.clone()];
        let l = v["features"].as_array().unwrap_or(&one);
        return Ok(from_objects(
            l.iter()
                .map(|f| {
                    let mut o = f["properties"].as_object().cloned().unwrap_or_default();
                    o.insert("lng".into(), f["geometry"]["coordinates"][0].clone());
                    o.insert("lat".into(), f["geometry"]["coordinates"][1].clone());
                    o
                })
                .collect(),
        ));
    }
    let l = v.as_array().or_else(|| ["places", "sites", "drives", "trips"].iter().find_map(|k| v[*k].as_array())).map(obj).or_else(|| v.as_object().map(|o| vec![o.clone()])).unwrap_or_default();
    if l.is_empty() {
        Err(BAD.into())
    } else {
        Ok(from_objects(l))
    }
}
fn sheet(bytes: Vec<u8>) -> Res<Vec<Vec<String>>> {
    use calamine::{open_workbook_auto_from_rs, Data, Reader};
    let mut w = open_workbook_auto_from_rs(std::io::Cursor::new(bytes)).map_err(|_| "We could not open that file. Try saving it as CSV.")?;
    let r = w.worksheet_range_at(0).ok_or(BAD)?.map_err(|_| BAD)?;
    let day = |v: f64| (chrono::NaiveDate::from_ymd_opt(1899, 12, 30).unwrap_or_default() + chrono::Duration::days(v.floor() as i64)).format("%Y-%m-%d").to_string();
    Ok(r.rows()
        .take(MAX_ROWS + 1)
        .map(|r| {
            r.iter()
                .map(|c| match c {
                    Data::DateTime(d) if d.as_f64() >= 1.0 => day(d.as_f64()),
                    Data::DateTimeIso(t) => t.chars().take(10).collect(),
                    Data::Empty | Data::Error(_) => String::new(),
                    v => v.to_string().trim().to_string(),
                })
                .collect::<Vec<_>>()
        })
        .filter(|r: &Vec<String>| r.iter().any(|c| !c.is_empty()))
        .collect())
}
fn decode(b: Vec<u8>) -> String {
    let wide = |b: &[u8], f: fn([u8; 2]) -> u16| String::from_utf16_lossy(&b[2..].as_chunks::<2>().0.iter().map(|x| f(*x)).collect::<Vec<_>>());
    match b.as_slice() {
        [0xff, 0xfe, ..] => wide(&b, u16::from_le_bytes),
        [0xfe, 0xff, ..] => wide(&b, u16::from_be_bytes),
        // Older Windows files: every byte is one letter.
        _ => String::from_utf8(b).unwrap_or_else(|x| x.into_bytes().iter().map(|c| *c as char).collect()),
    }
}

fn read(a: &Value, names: Names, trips: bool) -> Res<Grid> {
    use base64::{engine::general_purpose::STANDARD, Engine};
    let plain: &[&str] = if trips { &["Date", "From", "To", "Distance", "Purpose"] } else { &["Name", "Address", "Type", "Note"] };
    let text = match a["data"].as_str() {
        Some(d) => {
            let b = STANDARD.decode(d).map_err(|_| BAD)?;
            if b.starts_with(b"PK") || b.starts_with(&[0xd0, 0xcf]) {
                return Ok(with_header(sheet(b)?, names, plain));
            }
            decode(b)
        }
        None => s(a, "text").to_string(),
    };
    let text = text.trim().trim_start_matches('\u{feff}');
    if text.starts_with(['{', '[']) {
        return json_grid(text);
    }
    if text.starts_with('<') {
        return map_xml(text);
    }
    let first = text.lines().next().unwrap_or("");
    let d = if text.contains('\t') {
        b'\t'
    } else if first.contains(';') {
        b';'
    } else {
        b','
    };
    let g = split(text, d);
    let head = g.first().is_some_and(|r| r.len() > 1 && r.iter().any(|c| names.iter().any(|(_, l)| l.contains(&clean(c).as_str()))));
    if trips || head || d == b'\t' {
        return Ok(with_header(g, names, plain));
    }
    Ok(lines(text))
}

/// A day written in the usual ways. Slashes mean month first, unless that cannot be right.
fn any_date(t: &str) -> Option<String> {
    use chrono::NaiveDate;
    let t = t.trim();
    let head: String = t.chars().take(10).collect();
    for f in ["%Y-%m-%d", "%Y/%m/%d", "%m/%d/%Y", "%d/%m/%Y", "%d.%m.%Y", "%d-%m-%Y", "%b %d, %Y", "%B %d, %Y", "%d %b %Y", "%d %B %Y", "%m/%d/%y"] {
        for x in [t, head.trim(), t.split(' ').next().unwrap_or(t)] {
            if let Ok(d) = NaiveDate::parse_from_str(x, f) {
                if (1990..2200).contains(&chrono::Datelike::year(&d)) {
                    return Some(d.format("%Y-%m-%d").to_string());
                }
            }
        }
    }
    None
}
fn any_time(t: &str) -> String {
    let t = t.trim().to_uppercase();
    for f in ["%H:%M", "%H:%M:%S", "%I:%M %p", "%I:%M%p", "%I:%M:%S %p"] {
        if let Ok(x) = chrono::NaiveTime::parse_from_str(&t, f) {
            return x.format("%H:%M").to_string();
        }
    }
    "09:00".into()
}

/// Reads a paste or a file. With `save`, adds what it found; otherwise only shows it.
pub fn paste(c: &Connection, set: &Value, a: &Value, save: bool) -> Res<Value> {
    let is_trips = s(a, "what") == "trips";
    let names = if is_trips { TRIPS } else { PLACES };
    let g = read(a, names, is_trips)?;
    if g.rows.len() > MAX_ROWS {
        return Err("That is more than 100,000 lines. Split it into smaller files.".into());
    }
    let mut used = HashSet::new();
    let at: std::collections::HashMap<&str, usize> = names
        .iter()
        .filter_map(|(k, l)| {
            let free = |j: &usize| !used.contains(j);
            let j = l
                .iter()
                .find_map(|n| (0..g.cols.len()).filter(free).find(|j| clean(&g.cols[*j]) == *n))
                .or_else(|| (0..g.cols.len()).filter(free).find(|j| l.iter().any(|n| n.len() > 3 && clean(&g.cols[*j]).contains(n))))?;
            used.insert(j);
            Some((*k, j))
        })
        .collect();
    let v = |r: &Vec<String>, k: &str| at.get(k).and_then(|j| r.get(*j)).map(|t| t.trim().to_string()).unwrap_or_default();
    let (mut show, mut n_ok, mut dup, mut seen) = (vec![], 0, 0, HashSet::new());
    let heads = g.cols.join(" ").to_lowercase();
    let km = if heads.contains("km") || heads.contains("kilomet") {
        true
    } else if heads.contains("mile") || heads.contains("(mi") {
        false
    } else {
        s(set, "units") == "km"
    };
    for r in &g.rows {
        if is_trips {
            let (from, to) = (v(r, "from"), v(r, "to"));
            if from.is_empty() || to.is_empty() || from == to {
                continue;
            }
            let Some(day) = any_date(&v(r, "date")) else { continue };
            let mi = match parse_num(&v(r, "dist")).filter(|x| *x > 0.0 && *x < 100_000.0) {
                Some(d) => {
                    if km {
                        d / MI_KM
                    } else {
                        d
                    }
                }
                None => match n(&trips::miles_between(c, &json!({"from": from, "to": to}))?, "mi") {
                    Some(m) => m,
                    None => continue,
                },
            };
            n_ok += 1;
            if show.len() < 6 {
                show.push(json!({"from": from, "to": to, "day": day, "mi": mi}));
            }
            if save {
                let (x, y) = (places::place_for(c, &from, &Value::Null)?, places::place_for(c, &to, &Value::Null)?);
                let more = json!({"purpose": v(r, "purpose"), "ticket": v(r, "ticket"), "parking": parse_num(&v(r, "parking")), "tolls": parse_num(&v(r, "tolls")), "pcur": set["cur"]});
                let kind = trips::guess(c, x, y)?;
                trips::insert(
                    c,
                    trips::New { start: to_ms(&day, &any_time(&v(r, "time")))?, dur: (mi / 27.0 * 60.0 + 3.0).round() as i64, from: x, to: y, kind, mi, src: "import", path: "", more: &more },
                )?;
            }
        } else {
            let name = v(r, "name");
            let addr = [v(r, "addr"), v(r, "city")].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(", ");
            let ll = v(r, "lat").parse::<f64>().ok().zip(v(r, "lng").parse::<f64>().ok());
            let text = ll.map(|(a, o)| format!("{a:.5}, {o:.5}")).unwrap_or_default();
            let name = if name.is_empty() && addr.is_empty() && ll.is_some() { format!("Place at {text}") } else { name };
            let key = [&name, &addr, &text].into_iter().find(|x| !x.is_empty()).cloned().unwrap_or_default().to_lowercase();
            if key.is_empty() {
                continue;
            }
            if !seen.insert(key) || places::find(c, &name)?.is_some() || places::find(c, &addr)?.is_some() {
                dup += 1;
                continue;
            }
            n_ok += 1;
            if show.len() < 6 {
                show.push(json!({"name": name, "addr": addr}));
            }
            if save {
                let ty = v(r, "type");
                let ty = ["Client", "Job site", "Office", "Warehouse", "Supplier", "Parking", "Home", "Other"].iter().find(|x| x.eq_ignore_ascii_case(&ty)).unwrap_or(&"Other");
                places::insert(
                    c,
                    &json!({"name": name, "addr": addr, "lat": ll.map(|x| x.0), "lng": ll.map(|x| x.1), "note": v(r, "note"), "coName": v(r, "coName"), "num": v(r, "num"), "type": ty}),
                )?;
            }
        }
    }
    if n_ok == 0 && dup == 0 {
        return Err(if is_trips { "Each line needs a date, a start, an end and the miles." } else { "We found no places in that." }.into());
    }
    Ok(json!({"rows": show, "n": n_ok, "dup": dup, "skipped": g.rows.len() - n_ok - dup}))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;
    fn p(text: &str, what: &str) -> Value {
        let c = db::open(":memory:", "").unwrap();
        let r = paste(&c, &json!({"units": "mi"}), &json!({"text": text, "what": what}), true).unwrap();
        let l = db::rows(&c, "SELECT name,addr,lat,lng FROM places ORDER BY id", []).unwrap();
        json!({"r": r, "l": l, "t": db::rows(&c, "SELECT day,hm,round(mi,2) AS mi,ticket FROM trips ORDER BY id", []).unwrap()})
    }
    #[test]
    fn places_from_many_shapes() {
        let v =
            p("Ashdown School: 120 Orchard Avenue, Larkfield\n58 Tannery Way, Larkfield\n41.5868, -93.6250\nhttps://www.google.com/maps/@41.6001,-93.7001,15z\n58 Tannery Way, Larkfield", "places");
        assert_eq!((v["r"]["n"].as_i64(), v["r"]["dup"].as_i64()), (Some(4), Some(1)));
        assert_eq!(v["l"][0]["name"], "Ashdown School");
        assert_eq!(v["l"][3]["lat"], 41.6001);
        let v = p("Name,Street Address,City,Company\n\"Mill, Old\",31 Weaver Lane,Larkfield,Weaver Homes\n", "places");
        assert_eq!(v["l"][0], json!({"name": "Mill, Old", "addr": "31 Weaver Lane, Larkfield", "lat": null, "lng": null}));
        let v = p("<kml><Document><Placemark><name>A &amp; B</name><Point><coordinates>-93.5,41.5,0</coordinates></Point></Placemark></Document></kml>", "places");
        assert_eq!(v["l"][0], json!({"name": "A & B", "addr": "", "lat": 41.5, "lng": -93.5}));
        let v = p("<gpx><wpt lat=\"41.5\" lon=\"-93.5\"><name>W</name></wpt></gpx>", "places");
        assert_eq!(v["l"][0]["lng"], -93.5);
        let v = p(r#"{"type":"FeatureCollection","features":[{"geometry":{"coordinates":[-93.5,41.5]},"properties":{"name":"G"}}]}"#, "places");
        assert_eq!(v["l"][0]["lat"], 41.5);
    }
    #[test]
    fn drives_with_km_dates_and_times() {
        let v = p("Date\tStart time\tFrom\tTo\tDistance (km)\tTicket\n12/28/2026\t8:05 AM\tDepot\tSchool\t16,09344\tNB-1\n28.12.2026\t\tSchool\tDepot\t10\t\n\t\tx\ty\t3\t", "trips");
        assert_eq!(v["r"]["n"], 2);
        assert_eq!(v["r"]["skipped"], 1);
        assert_eq!(v["t"][0], json!({"day": "2026-12-28", "hm": "08:05", "mi": 10.0, "ticket": "NB-1"}));
        assert_eq!(v["t"][1]["day"], "2026-12-28");
    }
    #[test]
    fn junk_says_so() {
        let c = db::open(":memory:", "").unwrap();
        for (t, w) in [("{\"a\":", "places"), ("<kml>", "places"), ("hello there", "trips")] {
            assert!(paste(&c, &json!({}), &json!({"text": t, "what": w}), false).is_err(), "{t}");
        }
    }
}
