//! Writes files: Excel, OpenDocument, CSV, TSV, web page, text, Markdown, JSON, XML, KML, GPX and GeoJSON.

use crate::{
    db, places,
    text::{self, Cell, Table},
    util::*,
};
use rusqlite::Connection;
use serde_json::{json, Map, Value};
use std::io::Write;

fn x(t: &str) -> String {
    t.chars().filter(|c| !c.is_control() || matches!(c, '\n' | '\t')).collect::<String>().replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}
/// Stops a spreadsheet from running text as a formula.
fn safe(c: &Cell) -> String {
    let t = c.text();
    match c {
        Cell::T(_) if t.starts_with(['=', '+', '@', '\t', '\r']) || (t.starts_with('-') && t.parse::<f64>().is_err()) => format!("'{t}"),
        _ => t,
    }
}

fn csv_(tb: &Table, d: u8) -> Res<Vec<u8>> {
    let mut w = csv::WriterBuilder::new().delimiter(d).from_writer(vec![]);
    w.write_record(&tb.cols).map_err(e)?;
    for r in tb.rows.iter().chain(if d == b'\t' { tb.total.as_ref() } else { None }) {
        w.write_record(r.iter().map(safe)).map_err(e)?;
    }
    w.into_inner().map_err(e)
}
fn xlsx(tb: &Table) -> Res<Vec<u8>> {
    use rust_xlsxwriter::{Format, Workbook};
    let mut wb = Workbook::new();
    let bold = Format::new().set_bold();
    let sh = wb.add_worksheet();
    sh.set_name("FluidMileage").map_err(e)?;
    sh.set_freeze_panes(1, 0).map_err(e)?;
    for (j, h) in tb.cols.iter().enumerate() {
        let w = tb.rows.iter().take(200).map(|r| r[j].text().chars().count()).chain([h.chars().count()]).max().unwrap_or(8);
        sh.set_column_width(j as u16, (w + 2).min(44) as f64).map_err(e)?;
        sh.write_string_with_format(0, j as u16, h, &bold).map_err(e)?;
    }
    for (k, r) in tb.rows.iter().chain(&tb.total).enumerate() {
        let last = k == tb.rows.len();
        for (j, v) in r.iter().enumerate() {
            let (a, b) = (k as u32 + 1, j as u16);
            match v {
                Cell::N(v) if last => sh.write_number_with_format(a, b, *v, &bold),
                Cell::N(v) => sh.write_number(a, b, *v),
                Cell::T(t) if t.is_empty() => continue,
                Cell::T(t) if last => sh.write_string_with_format(a, b, t, &bold),
                Cell::T(t) => sh.write_string(a, b, t),
            }
            .map_err(e)?;
        }
    }
    wb.save_to_buffer().map_err(e)
}
fn ods(tb: &Table) -> Res<Vec<u8>> {
    use zip::{write::SimpleFileOptions, CompressionMethod, ZipWriter};
    const M: &str = "application/vnd.oasis.opendocument.spreadsheet";
    let head = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n";
    let mut z = ZipWriter::new(std::io::Cursor::new(vec![]));
    // The type has to come first and unpacked, so programs can recognize the file.
    z.start_file("mimetype", SimpleFileOptions::default().compression_method(CompressionMethod::Stored)).map_err(e)?;
    z.write_all(M.as_bytes()).map_err(e)?;
    let o = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    z.start_file("META-INF/manifest.xml", o).map_err(e)?;
    write!(z, "{head}<manifest:manifest xmlns:manifest=\"urn:oasis:names:tc:opendocument:xmlns:manifest:1.0\" manifest:version=\"1.2\"><manifest:file-entry manifest:full-path=\"/\" manifest:media-type=\"{M}\"/><manifest:file-entry manifest:full-path=\"content.xml\" manifest:media-type=\"text/xml\"/></manifest:manifest>").map_err(e)?;
    z.start_file("content.xml", o).map_err(e)?;
    write!(z, "{head}<office:document-content xmlns:office=\"urn:oasis:names:tc:opendocument:xmlns:office:1.0\" xmlns:table=\"urn:oasis:names:tc:opendocument:xmlns:table:1.0\" xmlns:text=\"urn:oasis:names:tc:opendocument:xmlns:text:1.0\" office:version=\"1.2\"><office:body><office:spreadsheet><table:table table:name=\"FluidMileage\">").map_err(e)?;
    let cols: Vec<Cell> = tb.cols.iter().cloned().map(Cell::T).collect();
    for r in std::iter::once(&cols).chain(&tb.rows).chain(&tb.total) {
        let cells: String = r
            .iter()
            .map(|c| match c {
                Cell::N(v) => format!("<table:table-cell office:value-type=\"float\" office:value=\"{v}\"><text:p>{v}</text:p></table:table-cell>"),
                Cell::T(t) => format!("<table:table-cell office:value-type=\"string\"><text:p>{}</text:p></table:table-cell>", x(t)),
            })
            .collect();
        write!(z, "<table:table-row>{cells}</table:table-row>").map_err(e)?;
    }
    write!(z, "</table:table></office:spreadsheet></office:body></office:document-content>").map_err(e)?;
    Ok(z.finish().map_err(e)?.into_inner())
}
pub fn html_table(tb: &Table) -> String {
    let row = |r: &Vec<Cell>, tag: &str| format!("<tr>{}</tr>", r.iter().map(|c| format!("<{tag}>{}</{tag}>", x(&c.text()))).collect::<String>());
    let head: Vec<Cell> = tb.cols.iter().cloned().map(Cell::T).collect();
    format!(
        "<table><thead>{}</thead><tbody>{}{}</tbody></table>",
        row(&head, "th"),
        tb.rows.iter().map(|r| row(r, "td")).collect::<String>(),
        tb.total.as_ref().map(|r| row(r, "th")).unwrap_or_default()
    )
}
fn html(tb: &Table, title: &str, money: bool) -> String {
    format!(
        "<!DOCTYPE html>\n<html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width\"><title>{0}</title><style>body{{font:15px system-ui,sans-serif;margin:32px;color:#15181c}}table{{border-collapse:collapse}}td,th{{border:1px solid #ccc;padding:6px 10px;text-align:left}}thead th{{background:#f0f2f4}}@media print{{body{{margin:0}}}}</style></head><body><h1>{0}</h1>{1}{2}</body></html>\n",
        x(title),
        html_table(tb),
        if money { format!("<p>{}</p>", text::GUESS) } else { String::new() }
    )
}
fn json_(tb: &Table) -> String {
    let l: Vec<Value> = tb
        .rows
        .iter()
        .map(|r| {
            Value::Object(
                tb.cols
                    .iter()
                    .cloned()
                    .zip(r.iter().map(|c| match c {
                        Cell::N(v) => json!(v),
                        Cell::T(t) => json!(t),
                    }))
                    .collect::<Map<_, _>>(),
            )
        })
        .collect();
    serde_json::to_string_pretty(&l).unwrap_or_default()
}
fn xml(tb: &Table) -> String {
    let tags: Vec<String> = tb.cols.iter().map(|c| c.split(" (").next().unwrap_or(c).to_lowercase().replace(' ', "_")).collect();
    let rows: String = tb.rows.iter().map(|r| format!("  <row>{}</row>\n", r.iter().zip(&tags).map(|(c, t)| format!("<{t}>{}</{t}>", x(&c.text()))).collect::<String>())).collect();
    format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<rows>\n{rows}</rows>\n")
}
fn md(tb: &Table) -> String {
    let line = |r: Vec<String>| format!("| {} |\n", r.iter().map(|c| c.replace('|', "\\|").replace('\n', " ")).collect::<Vec<_>>().join(" | "));
    let mut o = line(tb.cols.clone()) + &line(vec!["---".into(); tb.cols.len()]);
    for r in tb.rows.iter().chain(&tb.total) {
        o += &line(r.iter().map(Cell::text).collect());
    }
    o
}
/// Map files hold only places that have a spot on the map and are not private.
fn maps(fmt: &str, l: &[Value], hide: bool) -> String {
    let l: Vec<(&Value, f64, f64)> = l.iter().filter(|v| !(hide && i(v, "hide") == Some(1))).filter_map(|v| Some((v, n(v, "lat")?, n(v, "lng")?))).collect();
    let head = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n";
    match fmt {
        "geojson" => {
            serde_json::to_string_pretty(&json!({"type": "FeatureCollection", "features": l.iter().map(|(v, a, o)| json!({"type": "Feature", "geometry": {"type": "Point", "coordinates": [o, a]},
            "properties": {"name": s(v, "name"), "number": s(v, "num"), "company": s(v, "coName"), "address": s(v, "addr"), "type": s(v, "type"), "note": s(v, "note")}})).collect::<Vec<_>>()}))
            .unwrap_or_default()
        }
        "kml" => format!(
            "{head}<kml xmlns=\"http://www.opengis.net/kml/2.2\"><Document>\n{}</Document></kml>\n",
            l.iter()
                .map(|(v, a, o)| format!(
                    "  <Placemark><name>{}</name><address>{}</address><description>{}</description><Point><coordinates>{o},{a}</coordinates></Point></Placemark>\n",
                    x(s(v, "name")),
                    x(s(v, "addr")),
                    x(s(v, "note"))
                ))
                .collect::<String>()
        ),
        _ => format!(
            "{head}<gpx version=\"1.1\" creator=\"FluidMileage\" xmlns=\"http://www.topografix.com/GPX/1/1\">\n{}</gpx>\n",
            l.iter().map(|(v, a, o)| format!("  <wpt lat=\"{a}\" lon=\"{o}\"><name>{}</name><desc>{}</desc></wpt>\n", x(s(v, "name")), x(s(v, "note")))).collect::<String>()
        ),
    }
}

fn all_places(c: &Connection, a: &Value) -> Res<Vec<Value>> {
    let mut a = a.clone();
    a["known"] = json!(true);
    a["limit"] = json!(-1);
    a["offset"] = json!(0);
    Ok(places::list(c, &a)?["rows"].as_array().cloned().unwrap_or_default())
}
/// Makes one file. `scope` is a totals scope, or `{places: true, q, f}`.
pub fn make(c: &Connection, fmt: &str, scope: &Value, title: &str) -> Res<Vec<u8>> {
    let set = crate::recalc::settings(c);
    let hide = b(&set, "hide");
    let (tb, l) = if b(scope, "places") {
        let l = all_places(c, scope)?;
        if matches!(fmt, "kml" | "gpx" | "geojson") {
            return Ok(maps(fmt, &l, hide).into_bytes());
        }
        (text::places(&l, hide), l)
    } else {
        if fmt == "txt" {
            return Ok(text::drives(c, scope)?.into_bytes());
        }
        (text::table(c, scope)?, vec![])
    };
    Ok(match fmt {
        "xlsx" => xlsx(&tb)?,
        "ods" => ods(&tb)?,
        // The mark at the start makes Excel read accents the right way.
        "csv" => [b"\xef\xbb\xbf".to_vec(), csv_(&tb, b',')?].concat(),
        "tsv" => csv_(&tb, b'\t')?,
        "html" => html(&tb, title, b(&set, "pay") && !b(scope, "places")).into_bytes(),
        "table" => html_table(&tb).into_bytes(),
        "md" => md(&tb).into_bytes(),
        "json" => json_(&tb).into_bytes(),
        "xml" => xml(&tb).into_bytes(),
        "txt" => {
            let line = |v: &Value| match (hide && i(v, "hide") == Some(1), s(v, "addr")) {
                (true, _) => {
                    if s(v, "type") == "Home" {
                        "Home".into()
                    } else {
                        "Private place".to_string()
                    }
                }
                (_, a) if a.is_empty() || a == s(v, "name") => s(v, "name").into(),
                (_, a) => format!("{}: {a}", s(v, "name")),
            };
            l.iter().map(line).collect::<Vec<String>>().join("\n").into_bytes()
        }
        _ => return Err("We do not know that kind of file".into()),
    })
}
/// Text for the "Copy" button next to a place.
pub fn place_text(c: &Connection, id: i64) -> Res<String> {
    let v = db::row(c, "SELECT name,addr FROM places WHERE id=?", [id])?.ok_or("This place is gone")?;
    Ok(if s(&v, "addr").is_empty() || s(&v, "addr") == s(&v, "name") { s(&v, "name").into() } else { format!("{}: {}", s(&v, "name"), s(&v, "addr")) })
}
