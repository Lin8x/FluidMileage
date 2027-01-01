//! Made-up drives for tests, screenshots and trying things out. Everyone and everywhere in here is invented.

use crate::{places, trips, util::*};
use rusqlite::Connection;
use serde_json::json;

/// name, company, type, street, lat, lng
const SITES: [(&str, &str, &str, &str, f64, f64); 10] = [
    ("Home", "", "Home", "18 Alder Court", 41.7960, -93.8854),
    ("Northbeam Office", "Northbeam", "Office", "1 Meridian Square", 41.8611, -93.7384),
    ("Kiln Street Clinic", "Kiln Health", "Client", "410 Kiln Street", 41.8611, -93.6460),
    ("Kiln Dental", "Kiln Health", "Client", "52 Harbor Walk", 41.8270, -93.5788),
    ("Larkfield Tower", "City of Larkfield", "Client", "9 Exchange Place", 41.7960, -93.7048),
    ("Old Mill Lofts", "Weaver Homes", "Job site", "31 Weaver Lane", 41.7371, -93.7720),
    ("Quarry Road Substation", "Larkfield Power", "Job site", "77 Quarry Road", 41.7650, -93.5788),
    ("Brightline Parts", "Brightline", "Supplier", "58 Tannery Way", 41.8952, -93.8686),
    ("Ashdown School", "City of Larkfield", "Client", "120 Orchard Avenue", 41.8952, -93.5956),
    ("Northbeam Depot", "Northbeam", "Warehouse", "200 Foundry Road", 41.8270, -93.8140),
];
const DAYS: [&[(&str, usize, usize, &str, &str)]; 3] = [
    &[
        ("08:05", 0, 1, "", ""),
        ("08:50", 1, 2, "Boiler service", "NB-1042"),
        ("10:40", 2, 3, "New thermostat", "NB-1043"),
        ("13:10", 3, 4, "Site survey", "NB-1077"),
        ("15:05", 4, 5, "Lift inspection", "NB-1055"),
        ("16:35", 5, 1, "Back to the office", ""),
        ("17:20", 1, 0, "", ""),
    ],
    &[("08:10", 0, 1, "", ""), ("09:05", 1, 6, "Panel replacement", "NB-1061"), ("12:20", 6, 7, "Pick up valves", "NB-1061"), ("14:05", 7, 1, "", ""), ("17:15", 1, 0, "", "")],
    &[
        ("08:02", 0, 1, "", ""),
        ("09:20", 1, 8, "Heating fault", "NB-1039"),
        ("11:40", 8, 9, "Return faulty pump", "NB-1039"),
        ("14:30", 9, 2, "Boiler service", "NB-1042"),
        ("16:10", 2, 1, "", ""),
        ("17:12", 1, 0, "", ""),
    ],
];

/// Fills an empty database with about `drives` drives ending on `today`, and `extra` more places.
pub fn fill(c: &Connection, today: &str, drives: usize, extra: usize) -> Res<()> {
    let mut ids = vec![];
    for (name, co, ty, street, lat, lng) in SITES {
        ids.push(places::insert(c, &json!({"name": name, "coName": co, "type": ty, "addr": format!("{street}, Larkfield"), "lat": lat, "lng": lng, "hide": ty == "Home"}))?);
    }
    let words = ["Harvest", "Granite", "Maple", "Copper", "Summit", "Chapel", "Station", "Orchard", "Market", "Garden"];
    for k in 0..extra {
        let w = words[k % 10];
        let ty = ["Client", "Job site", "Supplier", "Warehouse"][k % 4];
        ids.push(places::insert(c, &json!({"name": format!("{w} {} {}", ["Clinic", "Tower", "Works", "School", "Plaza"][k / 10 % 5], k + 100), "coName": format!("{} {}", words[k / 7 % 10], ["Foods", "Health", "Homes", "Energy"][k % 4]),
            "type": ty, "addr": format!("{} {w} Street, Larkfield", k % 900 + 1), "lat": 41.6 + (k * 37 % 500) as f64 / 1000.0, "lng": -93.9 + (k * 53 % 500) as f64 / 1000.0}))?);
    }
    let (mut n, mut back) = (0, 0);
    while n < drives {
        let day = add_days(today, -back)?;
        back += 1;
        if back > 1 && matches!(local(to_ms(&day, "12:00")?).2, 0 | 6) && drives < 20_000 {
            continue;
        }
        for (j, (hm, f, t, what, ticket)) in DAYS[(back as usize - 1) % 3].iter().enumerate() {
            let (a, b) = (SITES[*f], SITES[*t]);
            let mi = round(meters((a.4, a.5), (b.4, b.5)) / M_MI * 1.3, 1);
            let kind = trips::guess(c, ids[*f], ids[*t])?;
            let from = ids[*f];
            let to = if extra > 0 && j > 0 && j < 4 && back > 7 { ids[10 + (n * 31) % extra] } else { ids[*t] };
            let path = format!("{:.5},{:.5};{:.5},{:.5};{:.5},{:.5}", a.4, a.5, a.4, b.5, b.4, b.5);
            let more = json!({"purpose": what, "ticket": ticket, "parking": if *t == 4 { 14.0 } else { 0.0 }, "tolls": if *t == 6 { 2.75 } else { 0.0 }});
            trips::insert(c, trips::New { start: to_ms(&day, hm)?, dur: (mi * 2.2 + 3.0) as i64, from, to, kind, mi, src: if n % 19 == 3 { "manual" } else { "auto" }, path: &path, more: &more })?;
            n += 1;
        }
    }
    Ok(())
}
