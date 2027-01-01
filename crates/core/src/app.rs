//! One door for every screen: `App::call("command", {...})`.

use crate::{backup, db, export, import, money, places, recalc, sample, text, totals, track, trips, util::*};
use base64::{engine::general_purpose::STANDARD, Engine};
use rusqlite::{params, Connection};
use serde_json::{json, Value};
use std::path::PathBuf;

pub struct App {
    c: Connection,
    dir: PathBuf,
}

fn count(n: usize, one: &str, many: &str) -> String {
    format!("{} {}", group(n as f64, 0), if n == 1 { one } else { many })
}

impl App {
    /// Opens the encrypted database in `dir`. `key` is 64 hex digits kept by the system's password store.
    pub fn open(dir: impl Into<PathBuf>, key: &str) -> Res<Self> {
        let dir = dir.into();
        std::fs::create_dir_all(&dir).map_err(e)?;
        let c = db::open(dir.join("fluidmileage.db").to_str().ok_or("This folder cannot be used")?, key)?;
        Ok(Self { c, dir })
    }
    pub fn in_memory() -> Res<Self> {
        Ok(Self { c: db::open(":memory:", "")?, dir: std::env::temp_dir() })
    }
    pub fn call_json(&mut self, name: &str, args: &str) -> String {
        let r = serde_json::from_str(args).map_err(e).and_then(|a| self.call(name, &a));
        match r {
            Ok(v) => json!({"ok": v}),
            Err(x) => json!({"err": x}),
        }
        .to_string()
    }

    /// A change that can be undone: it is logged, all or nothing, and the drives are worked out again.
    fn edit(&mut self, f: impl FnOnce(&Connection, &Value) -> Res<(String, Option<(String, String)>)>) -> Res<Value> {
        let tx = self.c.unchecked_transaction().map_err(e)?;
        let set = recalc::settings(&tx);
        db::undo_start(&tx)?;
        let (msg, days) = f(&tx, &set)?;
        db::undo_stop(&tx)?;
        db::log(&tx, &msg)?;
        recalc::run(&tx, days.as_ref().map(|d| (d.0.as_str(), d.1.as_str())))?;
        tx.commit().map_err(e)?;
        Ok(json!({"msg": msg, "undo": true}))
    }
    fn tx<T>(&mut self, f: impl FnOnce(&Connection) -> Res<T>) -> Res<T> {
        let tx = self.c.unchecked_transaction().map_err(e)?;
        let r = f(&tx)?;
        tx.commit().map_err(e)?;
        Ok(r)
    }

    pub fn call(&mut self, name: &str, a: &Value) -> Res<Value> {
        let id = || i(a, "id").ok_or_else(|| "Nothing was picked".to_string());
        Ok(match name {
            // ---- starting up ----
            "boot" => {
                let set = recalc::settings(&self.c);
                let keep = i(&set, "keep").unwrap_or(0);
                if keep > 0 {
                    self.purge(keep)?;
                }
                json!({
                    "set": recalc::settings(&self.c), "companies": places::companies(&self.c)?, "rate": self.rate_now(),
                    "drives": db::one::<i64, _>(&self.c, "SELECT count(*) FROM trips", [])?, "places": db::one::<i64, _>(&self.c, "SELECT count(*) FROM places", [])?,
                    "fxDay": db::meta(&self.c, "fxDay").unwrap_or_else(|| money::FX_BUILT_IN_DAY.into()),
                })
            }
            "set" => self.tx(|c| {
                let mut set = recalc::settings(c);
                let old = set.clone();
                for (k, v) in a.as_object().into_iter().flatten() {
                    if set.get(k).is_none() {
                        return Err(format!("There is no setting called {k}"));
                    }
                    set[k] = v.clone();
                }
                db::set_meta(c, "settings", &set.to_string())?;
                // Only these change what counts or what it is worth.
                if ["cur", "rate", "own", "pay", "costs", "toWork", "toHome", "wh", "wa", "wb", "wd", "kinds", "units"].iter().any(|k| old[*k] != set[*k]) {
                    recalc::run(c, None)?;
                }
                for (k, w) in [("toWork", "Count home to work"), ("toHome", "Count work to home"), ("wh", "Only count work hours"), ("needT", "Ticket number needed"), ("lock", "Lock after sending"), ("auto", "Find drives")] {
                    if old[k] != set[k] && b(&old, "ready") {
                        db::log(c, &format!("{w}: {}", if b(&set, k) { "on" } else { "off" }))?;
                    }
                }
                Ok(())
            })
            .map(|_| json!({"set": recalc::settings(&self.c), "rate": self.rate_now()}))?,

            // ---- days ----
            "day" => {
                let d = s(a, "day");
                json!({"trips": trips::day(&self.c, d)?, "top": totals::top_day(&self.c, s(a, "today"))?})
            }
            "days" => totals::days(&self.c, a)?,
            "trip" => trips::get(&self.c, id()?)?,
            "save_trip" => self.edit(|c, set| {
                let days = trips::save(c, set, a)?;
                Ok((if i(a, "id").is_some() { "Drive changed" } else if b(a, "back") { "Drive there and back added" } else { "Drive added" }.into(), Some(days)))
            })?,
            "delete_trip" => self.edit(|c, set| {
                let t = trips::get(c, id()?)?;
                if b(set, "lock") && !t["sent"].is_null() && !b(a, "unlocked") {
                    return Err("You sent this drive, so it is locked.".into());
                }
                c.execute("DELETE FROM trips WHERE id=?", [id()?]).map_err(e)?;
                let d = s(&t, "day").to_string();
                Ok((format!("Drive {} deleted", s(&t, "num")), Some((d.clone(), d))))
            })?,
            "sort_trip" => self.edit(|c, _| {
                let t = trips::get(c, id()?)?;
                let work = s(a, "kind") == "work";
                let k = if work {
                    trips::guess(c, i(&t, "pfrom").unwrap_or(0), i(&t, "pto").unwrap_or(0))?.filter(|k| k != "personal").unwrap_or("client".into())
                } else {
                    s(a, "kind").to_string()
                };
                c.execute("UPDATE trips SET kind=? WHERE id=?", params![k, id()?]).map_err(e)?;
                let d = s(&t, "day").to_string();
                Ok((if work { "Saved as work" } else { "Saved as personal" }.into(), Some((d.clone(), d))))
            })?,
            "join_trip" => self.edit(|c, set| trips::join(c, set, id()?).map(|d| ("Joined into one drive".into(), Some((d.clone(), d)))))?,
            "miles" => trips::miles_between(&self.c, a)?,

            // ---- totals ----
            "totals" => totals::totals(&self.c, a)?,
            "pairs" => totals::pairs(&self.c, a)?,
            "drives" => totals::drives(&self.c, a)?,
            "routes" => totals::routes(&self.c, a)?,
            "unsent" => totals::unsent(&self.c)?,
            "send" => self.edit(|c, _| {
                let n = totals::mark_sent(c, a)?;
                if n == 0 {
                    return Err("You already sent these.".into());
                }
                Ok((format!("Marked {} as sent", count(n, "drive", "drives")), None))
            })?,
            "save_cost" => self.edit(|c, _| {
                let amt = n(a, "amt").filter(|x| *x > 0.0).ok_or("Type how much you paid")?;
                date(s(a, "day"))?;
                let v = params![s(a, "day"), s(a, "cat"), amt, s(a, "cur"), s(a, "note"), i(a, "id")];
                let sql = if i(a, "id").is_some() { "UPDATE costs SET day=?,cat=?,amt=?,cur=?,note=? WHERE id=?" } else { "INSERT INTO costs(day,cat,amt,cur,note) VALUES(?1,?2,?3,?4,?5) RETURNING ?6" };
                if i(a, "id").is_some() { c.execute(sql, v).map_err(e)?; } else { c.query_row(sql, v, |_| Ok(())).map_err(e)?; }
                Ok((if i(a, "id").is_some() { "Cost changed" } else { "Cost added" }.into(), None))
            })?,
            "delete_cost" => self.edit(|c, _| {
                c.execute("DELETE FROM costs WHERE id=?", [id()?]).map_err(e)?;
                Ok(("Cost deleted".into(), None))
            })?,
            "convert" => {
                let fx = money::fx_load(db::meta(&self.c, "fx").as_deref());
                let l: Vec<Value> = a["l"].as_array().into_iter().flatten().map(|x| json!(money::convert(&fx, n(x, "amt").unwrap_or(0.0), s(x, "cur"), s(a, "to")))).collect();
                json!(l)
            }
            "fx" => {
                let (day, m) = money::fx_parse(a["xml"].as_str().unwrap_or(""))?;
                self.tx(|c| {
                    db::set_meta(c, "fx", &serde_json::to_string(&m).map_err(e)?)?;
                    db::set_meta(c, "fxDay", &day)?;
                    recalc::run(c, None)
                })?;
                json!({"fxDay": day})
            }

            // ---- places ----
            "places" => places::list(&self.c, a)?,
            "place" => places::get(&self.c, id()?)?.ok_or("This place is gone")?,
            "companies" => json!(places::companies(&self.c)?),
            "suggest" => places::suggest(&self.c, a)?,
            "find" => match places::find(&self.c, s(a, "q"))? {
                Some(x) => places::get(&self.c, x)?.unwrap_or_default(),
                None => Value::Null,
            },
            "save_place" => self.edit(|c, _| {
                let old = i(a, "id").is_some();
                places::save(c, a)?;
                Ok((if old { "Place changed" } else { "Place saved" }.into(), None))
            })?,
            "skip_place" => self.edit(|c, _| {
                let p = places::get(c, id()?)?.ok_or("This place is gone")?;
                let name = if s(&p, "addr").is_empty() { format!("Place at {:.5}, {:.5}", n(&p, "lat").unwrap_or(0.0), n(&p, "lng").unwrap_or(0.0)) } else { s(&p, "addr").to_string() };
                c.execute("UPDATE places SET unknown=0,name=? WHERE id=?", params![name, id()?]).map_err(e)?;
                Ok(("Skipped. It is saved by its address.".into(), None))
            })?,
            "delete_place" => self.edit(|c, _| {
                let x = id()?;
                if db::one::<i64, _>(c, "SELECT count(*) FROM trips WHERE pfrom=?1 OR pto=?1", [x])? > 0 {
                    return Err("You have drives to this place, so it has to stay.".into());
                }
                c.execute("DELETE FROM places WHERE id=?", [x]).map_err(e)?;
                Ok(("Place deleted".into(), None))
            })?,
            "save_company" => self.edit(|c, _| places::save_company(c, a).map(|_| ("Company changed".into(), None)))?,
            // Spots the phone found that still need an address, and the answer for one of them.
            "no_address" => json!(db::rows(&self.c, "SELECT id,lat,lng FROM places WHERE addr='' AND lat IS NOT NULL ORDER BY last DESC LIMIT 20", [])?),
            "set_address" => self.tx(|c| {
                c.execute("UPDATE places SET addr=?,name=CASE WHEN unknown=1 THEN 'New place near '||? ELSE name END WHERE id=? AND addr=''", params![s(a, "addr"), s(a, "addr").split(',').next().unwrap_or(""), id()?]).map_err(e)?;
                Ok(json!(null))
            })?,
            "setup_places" => self.edit(|c, _| {
                for (k, name, ty) in [("home", "Home", "Home"), ("work", "Work", "Office")] {
                    let v = &a[k];
                    if s(v, "addr").is_empty() {
                        continue;
                    }
                    let old = db::one::<i64, _>(c, "SELECT id FROM places WHERE type=? ORDER BY visits DESC LIMIT 1", [ty]).ok();
                    let known = old.and_then(|x| places::get(c, x).ok().flatten()).unwrap_or_default();
                    places::save(c, &json!({"id": old, "name": if s(&known, "name").is_empty() { name } else { s(&known, "name") }, "type": ty, "addr": s(v, "addr"), "lat": v["lat"], "lng": v["lng"], "hide": ty == "Home", "coName": s(&known, "coName"), "num": s(&known, "num"), "note": s(&known, "note")}))?;
                }
                Ok(("Places saved".into(), None))
            })?,

            // ---- copying and files ----
            "copy" => json!(match s(a, "what") {
                "day" => text::day(&self.c, s(a, "day"))?,
                "place" => export::place_text(&self.c, id()?)?,
                _ => text::drives(&self.c, &a["scope"])?,
            }),
            // the same table twice: as tabs for a spreadsheet, and as a web table for a mail
            "copy_table" => {
                let f = |fmt| export::make(&self.c, fmt, &a["scope"], "").map(|x| String::from_utf8_lossy(&x).to_string());
                json!({"text": f("tsv")?, "html": f("table")?})
            }
            "export" => json!(STANDARD.encode(export::make(&self.c, s(a, "fmt"), &a["scope"], s(a, "title"))?)),
            "paste" => import::paste(&self.c, &recalc::settings(&self.c), a, false)?,
            "paste_save" => self.edit(|c, set| {
                let r = import::paste(c, set, a, true)?;
                let n = i(&r, "n").unwrap_or(0) as usize;
                if n == 0 {
                    return Err("Nothing new to add".into());
                }
                Ok((format!("Added {}", if s(a, "what") == "trips" { count(n, "drive", "drives") } else { count(n, "place", "places") }), None))
            })?,
            "backup" => json!(STANDARD.encode(backup::make(&self.c, &self.dir.join("backup.tmp"), s(a, "pass"))?)),
            "restore" => {
                let d = STANDARD.decode(s(a, "data")).map_err(|_| "We could not open that file.")?;
                backup::restore(&self.c, &self.dir.join("restore.tmp"), &d, s(a, "pass"))?;
                db::log(&self.c, "Brought back a backup")?;
                recalc::run(&self.c, None)?;
                Value::Null
            }

            // ---- history ----
            "log" => json!(db::rows(&self.c, "SELECT at,what FROM log ORDER BY id DESC LIMIT ? OFFSET ?", [i(a, "limit").unwrap_or(100), i(a, "offset").unwrap_or(0)])?),
            "undo" => self.tx(|c| {
                if !db::undo(c)? {
                    return Err("There is nothing to undo".into());
                }
                db::log(c, &format!("Undid: {}", s(a, "msg")))?;
                recalc::run(c, None)?;
                Ok(Value::Null)
            })?,
            "erase" => self.tx(|c| {
                c.execute_batch("DELETE FROM companies; DELETE FROM places; DELETE FROM trips; DELETE FROM costs; DELETE FROM meta; DELETE FROM log; DELETE FROM points; DELETE FROM temp.undo;").map_err(e)?;
                Ok(Value::Null)
            })?,

            // ---- finding drives ----
            "track" => {
                let now = i(a, "now").unwrap_or_else(now_ms);
                self.tx(|c| {
                    let r = track::ingest(c, a, now)?;
                    if let (Some(x), Some(y)) = (r["from"].as_str(), r["to"].as_str()) {
                        db::log(c, &format!("Found {}", count(i(&r, "saved").unwrap_or(0) as usize, "drive", "drives")))?;
                        recalc::run(c, Some((x, y)))?;
                    }
                    Ok(r)
                })?
            }
            // Only for tests, screenshots and the speed check.
            "sample" => self.tx(|c| {
                sample::fill(c, s(a, "today"), i(a, "drives").unwrap_or(600) as usize, i(a, "places").unwrap_or(0) as usize)?;
                recalc::run(c, None)?;
                Ok(Value::Null)
            })?,
            _ => return Err(format!("Unknown command {name}")),
        })
    }

    fn rate_now(&self) -> Value {
        let set = recalc::settings(&self.c);
        match money::rate(s(&set, "rate")) {
            Some(r) => {
                let v = money::step(&r, &local(now_ms()).0).1;
                let k = if r.km == (s(&set, "units") == "km") {
                    1.0
                } else if r.km {
                    MI_KM
                } else {
                    1.0 / MI_KM
                };
                let fx = money::fx_load(db::meta(&self.c, "fx").as_deref());
                json!({"v": v, "cur": r.cur, "km": r.km, "ten": money::convert(&fx, v * k * 10.0, r.cur, s(&set, "cur"))})
            }
            None => json!({"v": set["own"], "cur": set["cur"], "km": set["units"] == "km", "ten": n(&set, "own").unwrap_or(0.0) * 10.0}),
        }
    }
    /// Removes drives and costs older than the company's rule, when one is set.
    fn purge(&mut self, years: i64) -> Res<()> {
        let old = add_days(&local(now_ms()).0, -(years * 366))?;
        self.tx(|c| {
            let n = c.execute("DELETE FROM trips WHERE day<?", [&old]).map_err(e)?;
            c.execute("DELETE FROM costs WHERE day<?", [&old]).map_err(e)?;
            if n > 0 {
                db::log(c, &format!("Removed {} older than {years} years", count(n, "drive", "drives")))?;
            }
            Ok(())
        })
    }
}
