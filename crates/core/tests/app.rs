//! Whole stories, told through the same commands the screens use.

use fluidmileage_core::App;
use serde_json::{json, Value};

fn call(a: &mut App, c: &str, v: Value) -> Value {
    a.call(c, &v).unwrap_or_else(|e| panic!("{c}: {e}"))
}
fn sample(drives: usize, places: usize) -> App {
    let mut a = App::in_memory().unwrap();
    call(&mut a, "sample", json!({"today": "2026-12-31", "drives": drives, "places": places}));
    a
}
fn mi(v: &Value) -> f64 {
    v.as_f64().unwrap()
}
const DAY: &str = "2026-12-31";

#[test]
fn a_day_counts_work_to_home_but_not_home_to_work() {
    let mut a = sample(40, 0);
    call(&mut a, "set", json!({"toHome": true}));
    let t = call(&mut a, "day", json!({"day": DAY, "today": DAY}))["trips"].clone();
    let why: Vec<&str> = t.as_array().unwrap().iter().map(|t| t["why"].as_str().unwrap()).collect();
    assert_eq!(why, ["kind:toWork", "", "", "", "", "", ""]);
    let text = call(&mut a, "copy", json!({"what": "day", "day": DAY}));
    let text = text.as_str().unwrap();
    assert!(text.starts_with("Thursday, December 31, 2026\n1. Northbeam Office to Kiln Street Clinic: "), "{text}");
    assert!(text.contains("ticket NB-1042"));
    assert!(text.contains("Northbeam Office to Home"));
    assert!(!text.contains("Alder"), "a private place leaked: {text}");
    assert!(!text.contains('$'), "money is off");
}

#[test]
fn totals_add_up_and_drill_down_to_single_drives() {
    let mut a = sample(600, 0);
    call(&mut a, "set", json!({"pay": true, "costs": true}));
    for group in ["kind", "co"] {
        let r = json!({"a": "2026-12-02", "b": DAY, "group": group});
        let t = call(&mut a, "totals", r.clone());
        let yes = t["yes"].as_array().unwrap();
        assert!(yes.len() > 2);
        let all: f64 = yes.iter().map(|g| mi(&g["mi"])).sum();
        assert!((all - mi(&t["all"]["mi"])).abs() < 1e-6);
        let n: i64 = yes.iter().chain(t["no"].as_array().unwrap()).map(|g| g["n"].as_i64().unwrap()).sum();
        assert_eq!(n + t["all"]["ask"].as_i64().unwrap(), t["all"]["n"].as_i64().unwrap());
        let g = &yes[0];
        let mut r2 = r.clone();
        r2["key"] = g["key"].clone();
        let p = call(&mut a, "pairs", r2.clone());
        let row = &p["rows"][0];
        r2["from"] = row["pfrom"].clone();
        r2["to"] = row["pto"].clone();
        let d = call(&mut a, "drives", r2);
        assert_eq!(d["total"], row["n"]);
    }
}

#[test]
fn money_follows_the_day_and_the_company_rules() {
    let mut a = App::in_memory().unwrap();
    call(&mut a, "set", json!({"pay": true, "costs": true}));
    let d = |date: &str, to: &str| json!({"from": "Depot", "to": to, "date": date, "time": "10:00", "dist": "10", "kind": "client", "parking": "5", "pcur": "USD", "cnt": true});
    for (day, want) in [("2026-06-30", 7.25), ("2026-07-01", 7.6), ("2027-01-01", 7.65)] {
        call(&mut a, "save_trip", d(day, "Clinic"));
        let t = call(&mut a, "day", json!({"day": day, "today": day}));
        assert!((mi(&t["trips"][0]["pay"]) - want).abs() < 1e-6, "{day}");
        assert_eq!(t["trips"][0]["cost"], 5.0);
    }
    // A company that does not pay parking back
    let p = call(&mut a, "find", json!({"q": "Clinic"}));
    let mut v = p.clone();
    v["coName"] = json!("Kiln Health");
    call(&mut a, "save_place", v);
    let co = call(&mut a, "companies", json!({}))[0].clone();
    assert_eq!(co["code"], "KIL");
    call(&mut a, "save_company", json!({"id": co["id"], "name": "Kiln Health", "code": "KIL", "park": false}));
    let t = call(&mut a, "day", json!({"day": "2026-07-01", "today": DAY}));
    assert_eq!(t["trips"][0]["cost"], 0.0);
    // The UK pays less after 10,000 miles in a tax year that starts on April 6
    call(&mut a, "set", json!({"rate": "uk", "cur": "GBP"}));
    for day in ["2026-05-01", "2026-05-02"] {
        let mut v = d(day, "Clinic");
        v["dist"] = json!(6000);
        call(&mut a, "save_trip", v);
    }
    let t = call(&mut a, "day", json!({"day": "2026-05-02", "today": DAY}));
    assert!((mi(&t["trips"][0]["pay"]) - (4000.0 * 0.55 + 2000.0 * 0.25)).abs() < 1e-6);
}

#[test]
fn every_change_can_be_undone_and_is_written_down() {
    let mut a = sample(40, 0);
    let day = |a: &mut App| call(a, "day", json!({"day": DAY, "today": DAY}));
    let before = day(&mut a);
    let t = before["trips"][1].clone();
    let id = t["id"].clone();
    for (c, v) in [
        ("save_trip", json!({"id": id, "from": "Northbeam Office", "to": "A brand new place 5", "date": DAY, "time": "09:00", "dist": 99, "kind": "job", "cnt": false})),
        ("delete_trip", json!({"id": id})),
        ("join_trip", json!({"id": before["trips"][2]["id"]})),
        ("sort_trip", json!({"id": id, "kind": "personal"})),
        ("send", json!({"day": DAY})),
        ("save_place", json!({"id": t["pto"], "name": "Renamed", "skip": true})),
        ("paste_save", json!({"what": "trips", "text": "Date,From,To,Miles\n2026-12-31,Depot,Ashdown School,13.5"})),
    ] {
        let r = call(&mut a, c, v);
        assert_eq!(r["undo"], true);
        assert_ne!(day(&mut a), before, "{c} changed nothing");
        call(&mut a, "undo", json!({"msg": r["msg"]}));
        assert_eq!(day(&mut a), before, "{c} was not undone");
    }
    assert_eq!(call(&mut a, "log", json!({})).as_array().unwrap().len(), 14);
}

#[test]
fn a_failed_change_leaves_nothing_behind() {
    let mut a = sample(40, 0);
    let n = call(&mut a, "places", json!({}))["total"].clone();
    assert!(a.call("save_trip", &json!({"from": "Somewhere new", "to": "", "date": DAY, "dist": 4, "kind": "client"})).is_err());
    assert!(a.call("save_trip", &json!({"from": "Somewhere new", "to": "Else", "date": "not a day", "dist": 4})).is_err());
    assert_eq!(call(&mut a, "places", json!({}))["total"], n);
}

#[test]
fn sent_drives_are_locked_until_unlocked() {
    let mut a = sample(40, 0);
    call(&mut a, "send", json!({"day": DAY}));
    let t = call(&mut a, "day", json!({"day": DAY, "today": DAY}))["trips"][1].clone();
    let mut v = json!({"id": t["id"], "from": "Northbeam Office", "to": "Kiln Dental", "date": DAY, "time": "09:00", "dist": 9, "kind": "job"});
    assert!(a.call("save_trip", &v).unwrap_err().contains("locked"));
    assert!(a.call("delete_trip", &json!({"id": t["id"]})).is_err());
    v["unlocked"] = json!(true);
    call(&mut a, "save_trip", v);
    let t = call(&mut a, "trip", json!({"id": t["id"]}));
    assert!(t["hist"].to_string().contains("Distance: "));
    assert_eq!(t["edited"], 1);
    assert_ne!(t["gps"], t["mi"]);
}

#[test]
fn work_hours_leave_out_evenings_until_counted_by_hand() {
    let mut a = sample(40, 0);
    call(&mut a, "set", json!({"wh": true, "wa": "09:00", "wb": "15:00"}));
    let t = call(&mut a, "day", json!({"day": DAY, "today": DAY}))["trips"].clone();
    assert_eq!(t[1]["why"], "late");
    assert_eq!(t[2]["why"], "");
    let mut v = json!({"id": t[1]["id"], "from": "Northbeam Office", "to": "Kiln Street Clinic", "date": DAY, "time": "08:50", "dist": t[1]["mi"], "kind": "client", "cnt": false, "purpose": "x"});
    call(&mut a, "save_trip", v.clone());
    assert_eq!(call(&mut a, "trip", json!({"id": t[1]["id"]}))["why"], "late");
    v["cnt"] = json!(true);
    call(&mut a, "save_trip", v);
    assert_eq!(call(&mut a, "trip", json!({"id": t[1]["id"]}))["why"], "");
}

#[test]
fn every_kind_of_file_is_made_and_comes_back_in() {
    use base64::{engine::general_purpose::STANDARD, Engine};
    let mut a = sample(200, 30);
    call(&mut a, "set", json!({"fold": false, "me": {"n": "Ana Example", "e": "77", "c1": "Blue van", "c2": ""}}));
    let scope = json!({"a": "2026-12-01", "b": DAY});
    for f in ["xlsx", "ods", "csv", "tsv", "html", "txt", "md", "json", "xml"] {
        let d = call(&mut a, "export", json!({"fmt": f, "scope": scope, "title": "Last 30 days"}));
        let raw = STANDARD.decode(d.as_str().unwrap()).unwrap();
        assert!(raw.len() > 500, "{f}");
        assert!(!String::from_utf8_lossy(&raw).contains("18 Alder"), "{f} leaked a private place");
        if ["xlsx", "ods", "csv", "tsv", "json"].contains(&f) {
            let mut b = App::in_memory().unwrap();
            let r = call(&mut b, "paste_save", json!({"what": "trips", "data": d}));
            assert!(r["msg"].as_str().unwrap().starts_with("Added "), "{f}: {r}");
            let n = call(&mut b, "drives", json!({"a": "2026-12-01", "b": DAY, "all": true}))["total"].as_i64().unwrap();
            let want = call(&mut a, "drives", json!({"a": "2026-12-01", "b": DAY}))["total"].as_i64().unwrap();
            assert_eq!(n, want, "{f}");
        }
    }
    for f in ["xlsx", "ods", "csv", "tsv", "json", "kml", "gpx", "geojson", "html", "txt", "md", "xml"] {
        let d = call(&mut a, "export", json!({"fmt": f, "scope": {"places": true}, "title": "Places"}));
        if !["html", "txt", "md", "xml"].contains(&f) {
            let mut b = App::in_memory().unwrap();
            call(&mut b, "paste_save", json!({"what": "places", "data": d}));
            let n = call(&mut b, "places", json!({}))["total"].as_i64().unwrap();
            assert!(n >= 39, "{f}: {n}");
        }
    }
}

#[test]
fn text_that_looks_like_a_formula_stays_text() {
    use base64::{engine::general_purpose::STANDARD, Engine};
    let mut a = App::in_memory().unwrap();
    call(&mut a, "save_place", json!({"name": "=HYPERLINK(\"http://x\")", "addr": "1 A St"}));
    let d = call(&mut a, "export", json!({"fmt": "csv", "scope": {"places": true}}));
    assert!(String::from_utf8(STANDARD.decode(d.as_str().unwrap()).unwrap()).unwrap().contains("\"'=HYPERLINK"));
}

#[test]
fn backups_come_back_and_passwords_matter() {
    let dir = tempfile::tempdir().unwrap();
    let key = "ab".repeat(32);
    let mut a = App::open(dir.path(), &key).unwrap();
    call(&mut a, "sample", json!({"today": DAY, "drives": 60}));
    call(&mut a, "set", json!({"units": "km"}));
    let want = call(&mut a, "day", json!({"day": DAY, "today": DAY}));
    for pass in ["", "it's a \"good\" one"] {
        let f = call(&mut a, "backup", json!({"pass": pass}));
        let other = tempfile::tempdir().unwrap();
        let mut b = App::open(other.path(), &"cd".repeat(32)).unwrap();
        call(&mut b, "save_place", json!({"name": "Gone after"}));
        assert!(b.call("restore", &json!({"data": f, "pass": "wrong"})).is_err());
        assert_eq!(call(&mut b, "places", json!({}))["total"], 1);
        call(&mut b, "restore", json!({"data": f, "pass": pass}));
        assert_eq!(call(&mut b, "day", json!({"day": DAY, "today": DAY})), want);
        assert_eq!(call(&mut b, "boot", json!({}))["set"]["units"], "km");
        // nothing but the encrypted database stays on the disk
        assert!(std::fs::read_dir(other.path()).unwrap().flatten().all(|x| x.file_name().to_string_lossy().starts_with("fluidmileage.db")));
    }
}

#[test]
fn naming_a_new_place_sorts_its_drives() {
    let mut a = App::in_memory().unwrap();
    let t0 = 1_780_000_000_000i64;
    let p: Vec<Value> = (0..200).map(|k| json!([t0 + k * 5000, 41.6, -93.6 + (k.min(120) as f64) * 0.0009, 8.0, if k < 120 { 15.0 } else { 0.0 }])).collect();
    let r = call(&mut a, "track", json!({"points": p, "now": t0 + 3_600_000}));
    assert_eq!(r["saved"], 1);
    let l = call(&mut a, "drives", json!({"a": "2000-01-01", "b": "2100-01-01", "all": true}));
    let t = &l["rows"][0];
    assert_eq!((t["why"].as_str(), t["toUnknown"].as_i64()), (Some("ask"), Some(1)));
    for (id, name, ty) in [(&t["pfrom"], "Shop", "Office"), (&t["pto"], "Clinic", "Client")] {
        call(&mut a, "save_place", json!({"id": id, "name": name, "type": ty}));
    }
    assert_eq!(call(&mut a, "trip", json!({"id": t["id"]}))["kind"], "client");
    assert_eq!(call(&mut a, "miles", json!({"from": "Clinic", "to": "Shop"}))["how"], "past");
}

/// `cargo test --release -p fluidmileage-core --test app -- --ignored --nocapture`
#[test]
#[ignore = "speed check, run by scripts/bench.sh"]
fn fast_with_100_000_drives_and_20_000_places() {
    let dir = tempfile::tempdir().unwrap();
    let mut a = App::open(dir.path(), &"ab".repeat(32)).unwrap();
    call(&mut a, "sample", json!({"today": DAY, "drives": 100_000, "places": 20_000}));
    drop(a);
    let mut slow = vec![];
    let mut time = |n: &str, max: u128, f: &mut dyn FnMut()| {
        let t = std::time::Instant::now();
        f();
        let ms = t.elapsed().as_millis();
        println!("{n:34} {ms:>6} ms   (limit {max})");
        if ms > max {
            slow.push(n.to_string());
        }
    };
    let mut o = None;
    time("open", 300, &mut || o = Some(App::open(dir.path(), &"ab".repeat(32)).unwrap()));
    let mut a = o.unwrap();
    time("boot", 100, &mut || drop(call(&mut a, "boot", json!({}))));
    time("one day", 50, &mut || drop(call(&mut a, "day", json!({"day": DAY, "today": DAY}))));
    let y = json!({"a": "2000-01-01", "b": DAY, "group": "co"});
    time("totals of everything", 1000, &mut || drop(call(&mut a, "totals", y.clone())));
    time("totals of 30 days", 50, &mut || drop(call(&mut a, "totals", json!({"a": "2026-12-02", "b": DAY, "group": "kind"}))));
    time("map of everything", 1000, &mut || drop(call(&mut a, "routes", y.clone())));
    time("find places", 100, &mut || drop(call(&mut a, "places", json!({"q": "granite tower"}))));
    time("find in drives", 1000, &mut || drop(call(&mut a, "drives", json!({"a": "2000-01-01", "b": DAY, "f": {"q": "nb-1042"}}))));
    time("suggest", 100, &mut || drop(call(&mut a, "suggest", json!({"q": "kil"}))));
    time("save a drive", 100, &mut || drop(call(&mut a, "save_trip", json!({"from": "Kiln Dental", "to": "Larkfield Tower", "date": DAY, "time": "18:00", "dist": 9, "kind": "client"}))));
    time("rename a place", 1500, &mut || drop(call(&mut a, "save_place", json!({"id": 3, "name": "New name", "type": "Client"}))));
    time("turn money on", 3000, &mut || drop(call(&mut a, "set", json!({"pay": true}))));
    time("Excel file of everything", 20000, &mut || drop(call(&mut a, "export", json!({"fmt": "xlsx", "scope": y}))));
    assert!(slow.is_empty(), "too slow: {slow:?}");
}
