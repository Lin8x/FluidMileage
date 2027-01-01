//! Backups are database files of their own. With a password they are encrypted by SQLCipher too.

use crate::{db, util::*};
use rusqlite::Connection;
use std::path::Path;

const TABLES: [&str; 7] = ["companies", "places", "trips", "costs", "meta", "log", "points"];
const WRONG: &str = "That file or password is not right.";

fn attach(c: &Connection, path: &Path, pass: &str) -> Res<()> {
    c.execute("ATTACH DATABASE ? AS bak KEY ?", [path.to_str().ok_or(WRONG)?, pass]).map_err(|_| WRONG)?;
    Ok(())
}
/// Writes a full copy to `path` and returns its bytes. The file is removed again.
pub fn make(c: &Connection, path: &Path, pass: &str) -> Res<Vec<u8>> {
    let _ = std::fs::remove_file(path);
    attach(c, path, pass)?;
    let r = c.query_row("SELECT sqlcipher_export('bak')", [], |_| Ok(())).and_then(|_| c.execute_batch("PRAGMA bak.user_version=1;"));
    c.execute_batch("DETACH DATABASE bak").map_err(e)?;
    r.map_err(e)?;
    let out = std::fs::read(path).map_err(e);
    let _ = std::fs::remove_file(path);
    out
}
/// Replaces everything with what is in the backup. Nothing changes when the file cannot be read.
pub fn restore(c: &Connection, path: &Path, bytes: &[u8], pass: &str) -> Res<()> {
    std::fs::write(path, bytes).map_err(e)?;
    let r = attach(c, path, pass).and_then(|_| {
        let r = copy(c);
        c.execute_batch("DETACH DATABASE bak").map_err(e)?;
        r
    });
    let _ = std::fs::remove_file(path);
    r
}
fn copy(c: &Connection) -> Res<()> {
    let v: i64 = c.query_row("PRAGMA bak.user_version", [], |r| r.get(0)).map_err(|_| WRONG)?;
    if v < 1 || db::one::<i64, _>(c, "SELECT count(*) FROM bak.sqlite_master WHERE name='trips'", []).map_err(|_| WRONG)? == 0 {
        return Err(WRONG.into());
    }
    if v > 1 {
        return Err("This backup is from a newer FluidMileage. Update the app first.".into());
    }
    let tx = c.unchecked_transaction().map_err(e)?;
    for t in TABLES {
        let mut q = tx.prepare(&format!("SELECT name FROM pragma_table_info('{t}')")).map_err(e)?;
        let cols: Vec<String> = q.query_map([], |r| r.get(0)).map_err(e)?.collect::<Result<_, _>>().map_err(e)?;
        let cols = cols.join(",");
        tx.execute_batch(&format!("DELETE FROM main.{t}; INSERT INTO main.{t}({cols}) SELECT {cols} FROM bak.{t};")).map_err(|_| WRONG)?;
    }
    tx.commit().map_err(e)
}
