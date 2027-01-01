//! The encrypted database (SQLCipher) and one-step undo.

use crate::util::*;
use rusqlite::{params, types::ValueRef, Connection, Params};
use serde_json::{json, Map, Value};

const SCHEMA: &str = "
CREATE TABLE companies(id INTEGER PRIMARY KEY, name TEXT NOT NULL, code TEXT NOT NULL, acct TEXT NOT NULL DEFAULT '', park INTEGER NOT NULL DEFAULT 1);
CREATE TABLE places(
  id INTEGER PRIMARY KEY, num TEXT NOT NULL DEFAULT '', name TEXT NOT NULL, type TEXT NOT NULL DEFAULT 'Other', addr TEXT NOT NULL DEFAULT '',
  lat REAL, lng REAL, note TEXT NOT NULL DEFAULT '', co INTEGER, hide INTEGER NOT NULL DEFAULT 0, skip INTEGER NOT NULL DEFAULT 0,
  unknown INTEGER NOT NULL DEFAULT 0, visits INTEGER NOT NULL DEFAULT 0, last INTEGER NOT NULL DEFAULT 0);
CREATE INDEX places_co ON places(co);
CREATE INDEX places_lat ON places(lat);
CREATE INDEX places_num ON places(num);
CREATE INDEX places_name ON places(name COLLATE NOCASE);
-- day, hm and dow are the local calendar day, clock time and weekday where the drive happened.
-- why, gk, pay, cost, paid and co are worked out by recalc.rs from everything else.
CREATE TABLE trips(
  id INTEGER PRIMARY KEY, num TEXT NOT NULL, start INTEGER NOT NULL, dur INTEGER NOT NULL DEFAULT 0, day TEXT NOT NULL, hm TEXT NOT NULL, dow INTEGER NOT NULL,
  pfrom INTEGER NOT NULL, pto INTEGER NOT NULL, kind TEXT, mi REAL NOT NULL, gps REAL NOT NULL, src TEXT NOT NULL, edited INTEGER NOT NULL DEFAULT 0,
  off INTEGER NOT NULL DEFAULT 0, okh INTEGER NOT NULL DEFAULT 0, car TEXT NOT NULL DEFAULT '1', purpose TEXT NOT NULL DEFAULT '', ticket TEXT NOT NULL DEFAULT '',
  parking REAL NOT NULL DEFAULT 0, tolls REAL NOT NULL DEFAULT 0, pcur TEXT NOT NULL DEFAULT 'USD', odo1 REAL, odo2 REAL, made INTEGER NOT NULL DEFAULT 0,
  sent INTEGER, hist TEXT NOT NULL DEFAULT '[]', path TEXT NOT NULL DEFAULT '',
  why TEXT NOT NULL DEFAULT '', gk TEXT NOT NULL DEFAULT '', pay REAL NOT NULL DEFAULT 0, cost REAL NOT NULL DEFAULT 0, co INTEGER);
CREATE INDEX trips_start ON trips(start);
CREATE INDEX trips_day ON trips(day, why, mi);
CREATE INDEX trips_pair ON trips(pfrom, pto, start);
CREATE INDEX trips_to ON trips(pto);
CREATE TABLE costs(id INTEGER PRIMARY KEY, day TEXT NOT NULL, cat TEXT NOT NULL, amt REAL NOT NULL, cur TEXT NOT NULL, note TEXT NOT NULL DEFAULT '');
CREATE INDEX costs_day ON costs(day);
CREATE TABLE meta(k TEXT PRIMARY KEY, v TEXT NOT NULL);
CREATE TABLE log(id INTEGER PRIMARY KEY, at INTEGER NOT NULL, what TEXT NOT NULL);
-- location points that are not a finished drive yet
CREATE TABLE points(t INTEGER PRIMARY KEY, lat REAL NOT NULL, lng REAL NOT NULL, acc REAL NOT NULL, speed REAL NOT NULL);
PRAGMA user_version = 1;";

/// Each later version adds one entry here. Never change an old one.
const MIGRATIONS: &[&str] = &[SCHEMA];

/// The columns a person can change, per table. Undo puts these back.
const UNDO: &[(&str, &str)] = &[
    ("companies", "name,code,acct,park"),
    ("places", "num,name,type,addr,lat,lng,note,co,hide,skip,unknown,visits,last"),
    ("trips", "num,start,dur,day,hm,dow,pfrom,pto,kind,mi,gps,src,edited,off,okh,car,purpose,ticket,parking,tolls,pcur,odo1,odo2,made,sent,hist,path"),
    ("costs", "day,cat,amt,cur,note"),
    ("meta", "v"),
];

/// Opens (or creates) the database. `key` is 64 hex digits; an empty key means no encryption, for tests.
pub fn open(path: &str, key: &str) -> Res<Connection> {
    let mut c = if path == ":memory:" { Connection::open_in_memory() } else { Connection::open(path) }.map_err(e)?;
    if !key.is_empty() {
        if key.len() != 64 || !key.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err("The storage key is damaged".into());
        }
        c.pragma_update(None, "key", format!("x'{key}'")).map_err(e)?;
    }
    let v: i64 = c.query_row("PRAGMA user_version", [], |r| r.get(0)).map_err(|_| "Your saved drives could not be unlocked on this device".to_string())?;
    if v as usize > MIGRATIONS.len() {
        return Err("These drives were saved by a newer FluidMileage. Update the app to open them.".into());
    }
    c.execute_batch("PRAGMA journal_mode=WAL; PRAGMA synchronous=NORMAL; PRAGMA temp_store=MEMORY; PRAGMA secure_delete=ON; PRAGMA foreign_keys=OFF;").map_err(e)?;
    for m in &MIGRATIONS[v as usize..] {
        let tx = c.transaction().map_err(e)?;
        tx.execute_batch(m).map_err(e)?;
        tx.commit().map_err(e)?;
    }
    undo_triggers(&c)?;
    Ok(c)
}

/// SQLite's own undo recipe: temporary triggers write the opposite of every change into a list.
fn undo_triggers(c: &Connection) -> Res<()> {
    let mut sql = String::from("CREATE TEMP TABLE undo(n INTEGER PRIMARY KEY, sql TEXT NOT NULL); CREATE TEMP TABLE undo_on(x);");
    for (t, cols) in UNDO {
        let id = if *t == "meta" { "k" } else { "id" };
        let when = if *t == "meta" { "WHEN (SELECT count(*) FROM undo_on)>0 AND old.k NOT LIKE 'seq%'" } else { "WHEN (SELECT count(*) FROM undo_on)>0" };
        let all: Vec<&str> = std::iter::once(id).chain(cols.split(',')).collect();
        let set = cols.split(',').map(|c| format!("{c}='||quote(old.{c})||'")).collect::<Vec<_>>().join(",");
        let vals = all.iter().map(|c| format!("'||quote(old.{c})||'")).collect::<Vec<_>>().join(",");
        sql += &format!(
            "CREATE TEMP TRIGGER u_{t}_i AFTER INSERT ON main.{t} {} BEGIN INSERT INTO undo(sql) VALUES('DELETE FROM main.{t} WHERE {id}='||quote(new.{id})); END;
             CREATE TEMP TRIGGER u_{t}_u AFTER UPDATE OF {cols} ON main.{t} {when} BEGIN INSERT INTO undo(sql) VALUES('UPDATE main.{t} SET {set} WHERE {id}='||quote(old.{id})); END;
             CREATE TEMP TRIGGER u_{t}_d BEFORE DELETE ON main.{t} {when} BEGIN INSERT INTO undo(sql) VALUES('INSERT INTO main.{t}({}) VALUES({vals})'); END;",
            when.replace("old.k", "new.k"),
            all.join(",")
        );
    }
    c.execute_batch(&sql).map_err(e)
}
pub fn undo_start(c: &Connection) -> Res<()> {
    c.execute_batch("DELETE FROM temp.undo; INSERT INTO temp.undo_on VALUES(1);").map_err(e)
}
pub fn undo_stop(c: &Connection) -> Res<()> {
    c.execute_batch("DELETE FROM temp.undo_on;").map_err(e)
}
/// Puts everything back the way it was before the last change. Returns false when there is nothing to undo.
pub fn undo(c: &Connection) -> Res<bool> {
    let l: Vec<String> = {
        let mut q = c.prepare("SELECT sql FROM temp.undo ORDER BY n DESC").map_err(e)?;
        let r = q.query_map([], |r| r.get(0)).map_err(e)?.collect::<Result<_, _>>().map_err(e)?;
        r
    };
    for x in &l {
        c.execute(x, []).map_err(e)?;
    }
    c.execute("DELETE FROM temp.undo", []).map_err(e)?;
    Ok(!l.is_empty())
}

pub fn log(c: &Connection, what: &str) -> Res<()> {
    c.prepare_cached("INSERT INTO log(at, what) VALUES(?,?)").map_err(e)?.execute(params![now_ms(), what]).map_err(e)?;
    Ok(())
}
pub fn meta(c: &Connection, k: &str) -> Option<String> {
    c.prepare_cached("SELECT v FROM meta WHERE k=?").ok()?.query_row([k], |r| r.get(0)).ok()
}
pub fn set_meta(c: &Connection, k: &str, v: &str) -> Res<()> {
    c.prepare_cached("INSERT INTO meta(k,v) VALUES(?,?) ON CONFLICT(k) DO UPDATE SET v=excluded.v").map_err(e)?.execute([k, v]).map_err(e)?;
    Ok(())
}

/// Runs a query and returns each row as a JSON object named after its columns.
pub fn rows<P: Params>(c: &Connection, sql: &str, p: P) -> Res<Vec<Value>> {
    let mut q = c.prepare_cached(sql).map_err(e)?;
    let names: Vec<String> = q.column_names().into_iter().map(String::from).collect();
    let mut r = q.query(p).map_err(e)?;
    let mut out = vec![];
    while let Some(row) = r.next().map_err(e)? {
        let mut m = Map::with_capacity(names.len());
        for (i, k) in names.iter().enumerate() {
            m.insert(
                k.clone(),
                match row.get_ref(i).map_err(e)? {
                    ValueRef::Null => Value::Null,
                    ValueRef::Integer(x) => json!(x),
                    ValueRef::Real(x) => json!(x),
                    ValueRef::Text(x) => json!(String::from_utf8_lossy(x)),
                    ValueRef::Blob(_) => Value::Null,
                },
            );
        }
        out.push(Value::Object(m));
    }
    Ok(out)
}
pub fn row<P: Params>(c: &Connection, sql: &str, p: P) -> Res<Option<Value>> {
    Ok(rows(c, sql, p)?.into_iter().next())
}
pub fn one<T: rusqlite::types::FromSql, P: Params>(c: &Connection, sql: &str, p: P) -> Res<T> {
    c.prepare_cached(sql).map_err(e)?.query_row(p, |r| r.get(0)).map_err(e)
}

#[cfg(test)]
mod tests {
    use super::*;
    const KEY: &str = "00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff";

    #[test]
    fn file_is_encrypted_and_needs_its_key() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("x.db");
        let p = p.to_str().unwrap();
        let c = open(p, KEY).unwrap();
        c.execute("INSERT INTO companies(name,code) VALUES('SecretCompany','SEC')", []).unwrap();
        drop(c);
        let raw = std::fs::read(p).unwrap();
        assert!(!raw.starts_with(b"SQLite format 3"));
        assert!(!raw.windows(13).any(|w| w == b"SecretCompany"));
        assert!(open(p, &KEY.replace('0', "1")).is_err());
        assert_eq!(one::<String, _>(&open(p, KEY).unwrap(), "SELECT name FROM companies", []).unwrap(), "SecretCompany");
    }

    #[test]
    fn undo_reverses_inserts_updates_and_deletes() {
        let c = open(":memory:", "").unwrap();
        c.execute("INSERT INTO companies(name,code) VALUES('A','AAA'),('B''s','BBB')", []).unwrap();
        undo_start(&c).unwrap();
        c.execute_batch("UPDATE companies SET name='Z' WHERE code='AAA'; DELETE FROM companies WHERE code='BBB'; INSERT INTO companies(name,code) VALUES('C','CCC');").unwrap();
        undo_stop(&c).unwrap();
        assert!(undo(&c).unwrap());
        let l = rows(&c, "SELECT name FROM companies ORDER BY id", []).unwrap();
        assert_eq!(l, vec![json!({"name":"A"}), json!({"name":"B's"})]);
        assert!(!undo(&c).unwrap());
    }
}
