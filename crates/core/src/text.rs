//! The words that get copied, and the tables that go into files.

use crate::{db, money, recalc, totals, trips, util::*};
use rusqlite::{params_from_iter, Connection};
use serde_json::{json, Value};

pub const GUESS: &str = "Money amounts are a guess, not exact. Your company decides the final amount.";

pub struct Ctx {
    pub set: Value,
    names: std::collections::HashMap<String, String>,
    k: f64,
    pub cur: String,
}
#[derive(Clone)]
pub enum Cell {
    T(String),
    N(f64),
}
impl Cell {
    pub fn text(&self) -> String {
        match self {
            Cell::T(t) => t.clone(),
            Cell::N(v) => format!("{}", v),
        }
    }
}
fn t(x: impl Into<String>) -> Cell {
    Cell::T(x.into())
}
pub struct Table {
    pub cols: Vec<String>,
    pub rows: Vec<Vec<Cell>>,
    /// a last line for people; data formats for other programs leave it out
    pub total: Option<Vec<Cell>>,
}

fn f(v: &Value, k: &str) -> f64 {
    n(v, k).unwrap_or(0.0)
}
fn on(v: &Value, k: &str) -> bool {
    i(v, k) == Some(1)
}

impl Ctx {
    pub fn new(c: &Connection) -> Self {
        let set = recalc::settings(c);
        let k = if s(&set, "units") == "km" { MI_KM } else { 1.0 };
        Self { names: recalc::kind_names(&set), cur: s(&set, "cur").into(), k, set }
    }
    fn unit(&self) -> &str {
        if self.k == 1.0 {
            "miles"
        } else {
            "km"
        }
    }
    pub fn dist(&self, mi: f64) -> String {
        format!("{} {}", group(mi * self.k, 1), self.unit())
    }
    fn hidden(&self, v: &Value, side: &str) -> bool {
        b(&self.set, "hide") && on(v, &format!("{side}Hide"))
    }
    fn place(&self, v: &Value, side: &str) -> String {
        if self.hidden(v, side) {
            return if s(v, &format!("{side}Type")) == "Home" { "Home" } else { "Private place" }.into();
        }
        let n = s(v, &format!("{side}Name"));
        if n.is_empty() {
            "Unknown place".into()
        } else {
            n.into()
        }
    }
    fn num(&self, v: &Value, side: &str) -> String {
        if self.hidden(v, side) {
            String::new()
        } else {
            s(v, &format!("{side}Num")).into()
        }
    }
    /// A private place also keeps its company private.
    fn company(&self, v: &Value) -> String {
        let hidden = (self.hidden(v, "to") && v["toCo"] == v["co"]) || (self.hidden(v, "from") && v["fromCo"] == v["co"]);
        if hidden {
            String::new()
        } else {
            s(v, "coName").into()
        }
    }
    pub fn kind(&self, k: &str) -> String {
        self.names.get(k).cloned().unwrap_or_else(|| k.into())
    }
    pub fn why(&self, w: &str) -> String {
        match w {
            "" => String::new(),
            "ask" => "Needs an answer".into(),
            "off" => "You turned it off".into(),
            "late" => "Outside work hours".into(),
            "place" => "Place is not counted".into(),
            w => self.kind(w.trim_start_matches("kind:")),
        }
    }
    fn how(&self, v: &Value) -> String {
        let h = match s(v, "src") {
            "auto" => "Auto",
            "odometer" => "From dashboard",
            "import" => "From a file",
            _ => "By hand",
        };
        if on(v, "edited") {
            format!("{h}, then changed")
        } else {
            h.into()
        }
    }
    fn me(&self) -> Option<String> {
        let m = &self.set["me"];
        (!s(m, "n").is_empty()).then(|| {
            let mut o = s(m, "n").to_string();
            if !s(m, "e").is_empty() {
                o += &format!(", employee {}", s(m, "e"));
            }
            if !s(m, "c1").is_empty() && s(m, "c2").is_empty() {
                o += &format!(", {}", s(m, "c1"));
            }
            o
        })
    }
    fn car(&self, v: &Value) -> String {
        let m = &self.set["me"];
        if s(v, "car") == "2" && !s(m, "c2").is_empty() {
            s(m, "c2").into()
        } else {
            s(m, "c1").into()
        }
    }
    fn clock(&self, v: &Value) -> String {
        clock(s(v, "hm"), b(&self.set, "h24"))
    }
}

/// The drives of a scope, oldest first, the way someone keeps a log.
pub fn load(c: &Connection, a: &Value) -> Res<Vec<Value>> {
    let (w, p) = totals::scope(a, true);
    db::rows(c, &format!("SELECT {} FROM {} WHERE {w} ORDER BY t.start,t.id", trips::COLS, trips::JOIN), params_from_iter(p))
}
/// Puts repeated trips for the same reason together, the most driven first.
fn fold(l: &[Value]) -> Vec<Vec<&Value>> {
    let mut at = std::collections::HashMap::new();
    let mut o: Vec<Vec<&Value>> = vec![];
    for v in l {
        let k = (i(v, "pfrom"), i(v, "pto"), s(v, "gk").to_string(), s(v, "why").to_string());
        let j = *at.entry(k).or_insert_with(|| {
            o.push(vec![]);
            o.len() - 1
        });
        o[j].push(v);
    }
    o.sort_by_key(|q| std::cmp::Reverse(q.len()));
    o
}
fn sum(l: &[&Value], k: &str) -> f64 {
    l.iter().map(|v| f(v, k)).sum()
}
fn tickets(l: &[&Value]) -> Vec<String> {
    let mut o: Vec<String> = vec![];
    for v in l {
        let t = s(v, "ticket");
        if !t.is_empty() && !o.iter().any(|x| x == t) {
            o.push(t.into());
        }
    }
    o
}

/// Short text for one day, made for pasting into a message to a manager.
pub fn day(c: &Connection, day: &str) -> Res<String> {
    let x = Ctx::new(c);
    let l = load(c, &json!({"day": day}))?;
    let r: Vec<&Value> = l.iter().collect();
    let mut o: Vec<String> = x.me().into_iter().collect();
    o.push(long_day(day));
    for (j, v) in l.iter().enumerate() {
        let mut m = format!("{}. {} to {}: {}", j + 1, x.place(v, "from"), x.place(v, "to"), x.dist(f(v, "mi")));
        if !x.company(v).is_empty() {
            m += &format!(", {}", x.company(v));
        }
        if !s(v, "ticket").is_empty() {
            m += &format!(", ticket {}", s(v, "ticket"));
        }
        if f(v, "cost") > 0.0 {
            m += &format!(", parking and tolls {}", money::cash(f(v, "cost"), &x.cur));
        }
        o.push(m);
    }
    o.push(tail("Total: ", &x, &r));
    if b(&x.set, "pay") {
        o.push(GUESS.into());
    }
    Ok(o.join("\n"))
}
fn tail(head: &str, x: &Ctx, l: &[&Value]) -> String {
    let (p, q) = (sum(l, "pay"), sum(l, "cost"));
    let mut m = format!("{head}{}", x.dist(sum(l, "mi")));
    if b(&x.set, "pay") {
        m += &format!(", about {}", money::cash(p + q, &x.cur));
    } else if q > 0.0 {
        m += &format!(", parking and tolls {}", money::cash(q, &x.cur));
    }
    m
}
/// Text for any scope. Repeated trips share a line when that setting is on.
pub fn drives(c: &Connection, a: &Value) -> Res<String> {
    let x = Ctx::new(c);
    let l = load(c, a)?;
    let about = |q: &[&Value]| {
        let (v, tk) = (q[0], tickets(q));
        let mut p = vec![x.dist(sum(q, "mi")), x.kind(s(v, "gk"))];
        if !tk.is_empty() {
            p.push(format!("{} {}", if tk.len() > 1 { "tickets" } else { "ticket" }, tk.join(", ")));
        }
        if !s(v, "why").is_empty() {
            p.push("not counted".into());
        }
        if sum(q, "cost") > 0.0 {
            p.push(format!("parking and tolls {}", money::cash(sum(q, "cost"), &x.cur)));
        }
        if b(&x.set, "pay") && s(v, "why").is_empty() {
            p.push(format!("about {}", money::cash(sum(q, "pay"), &x.cur)));
        }
        p.join(", ")
    };
    let trip = |v: &Value| format!("{} to {}", x.place(v, "from"), x.place(v, "to"));
    let one = |v: &Value| format!("{}, {}: {}, {}", short_day(s(v, "day")), x.clock(v), trip(v), about(&[v]));
    let mut o: Vec<String> = x.me().into_iter().collect();
    if b(&x.set, "fold") {
        o.extend(fold(&l).iter().map(|q| if q.len() == 1 { one(q[0]) } else { format!("{}, {} times: {}", trip(q[0]), q.len(), about(q)) }));
    } else {
        o.extend(l.iter().map(one));
    }
    let y: Vec<&Value> = l.iter().filter(|v| s(v, "why").is_empty()).collect();
    o.push(String::new());
    o.push(tail(&format!("Total: {} counted {}, ", group(y.len() as f64, 0), if y.len() == 1 { "drive" } else { "drives" }), &x, &y));
    if b(&x.set, "pay") {
        o.push(GUESS.into());
    }
    Ok(o.join("\n"))
}

/// The same drives as a table, for spreadsheets and data files.
pub fn table(c: &Connection, a: &Value) -> Res<Table> {
    let x = Ctx::new(c);
    let l = load(c, a)?;
    let (folded, pay, cost) = (b(&x.set, "fold"), b(&x.set, "pay"), b(&x.set, "costs"));
    let mut cols: Vec<String> = if folded {
        ["From", "To", "Company", "Reason", "Tickets", "Times", "First day", "Last day"].iter().map(|x| x.to_string()).collect()
    } else {
        ["Drive number", "Date", "Start", "Minutes", "From", "From number", "To", "To number", "Company", "Reason", "What for", "Ticket", "How it was added"].iter().map(|x| x.to_string()).collect()
    };
    cols.push("Counted".into());
    let at = cols.len();
    cols.push(format!("Distance ({})", if x.k == 1.0 { "mi" } else { "km" }));
    if cost {
        cols.push(format!("Parking and tolls ({})", x.cur));
    }
    if pay {
        cols.push(format!("Money guess ({})", x.cur));
    }
    let m = x.set["me"].clone();
    let car = !s(&m, "c1").is_empty() && !folded;
    for (k, l) in [("n", "Name"), ("e", "Employee number")] {
        if !s(&m, k).is_empty() {
            cols.push(l.into());
        }
    }
    if car {
        cols.push("Car".into());
    }
    let end = |q: &[&Value]| {
        let w = x.why(s(q[0], "why"));
        let mut r = vec![t(if w.is_empty() { "Yes".into() } else { format!("No, {}", w.to_lowercase()) }), Cell::N(round(sum(q, "mi") * x.k, 1))];
        if cost {
            r.push(Cell::N(round(sum(q, "cost"), 2)));
        }
        if pay {
            r.push(Cell::N(round(sum(q, "pay"), 2)));
        }
        r.extend(["n", "e"].iter().filter(|k| !s(&m, k).is_empty()).map(|k| t(s(&m, k))));
        if car {
            r.push(t(x.car(q[0])));
        }
        r
    };
    let rows: Vec<Vec<Cell>> = if folded {
        fold(&l)
            .iter()
            .map(|q| {
                let v = q[0];
                let mut r = vec![
                    t(x.place(v, "from")),
                    t(x.place(v, "to")),
                    t(x.company(v)),
                    t(x.kind(s(v, "gk"))),
                    t(tickets(q).join("; ")),
                    Cell::N(q.len() as f64),
                    t(s(v, "day")),
                    t(s(q[q.len() - 1], "day")),
                ];
                r.extend(end(q));
                r
            })
            .collect()
    } else {
        l.iter()
            .map(|v| {
                let mut r = vec![
                    t(s(v, "num")),
                    t(s(v, "day")),
                    t(x.clock(v)),
                    Cell::N(f(v, "dur")),
                    t(x.place(v, "from")),
                    t(x.num(v, "from")),
                    t(x.place(v, "to")),
                    t(x.num(v, "to")),
                    t(x.company(v)),
                    t(x.kind(s(v, "gk"))),
                    t(s(v, "purpose")),
                    t(s(v, "ticket")),
                    t(x.how(v)),
                ];
                r.extend(end(&[v]));
                r
            })
            .collect()
    };
    let y: Vec<&Value> = l.iter().filter(|v| s(v, "why").is_empty()).collect();
    let mut total = vec![t(""); cols.len()];
    total[0] = t("Total counted");
    total[at] = Cell::N(round(sum(&y, "mi") * x.k, 1));
    if cost {
        total[at + 1] = Cell::N(round(sum(&y, "cost"), 2));
    }
    if pay {
        total[at + 1 + usize::from(cost)] = Cell::N(round(sum(&y, "pay"), 2));
    }
    Ok(Table { cols, rows, total: Some(total) })
}
/// Saved places as a table. Private ones show only that they exist.
pub fn places(l: &[Value], hide: bool) -> Table {
    let cols = ["Number", "Name", "Company", "Address", "Type", "Latitude", "Longitude", "Note", "Counted"].iter().map(|x| x.to_string()).collect();
    let num = |v: &Value, k: &str| n(v, k).map_or(t(""), |x| Cell::N(round(x, 6)));
    let rows = l
        .iter()
        .map(|v| {
            let yes = t(if on(v, "skip") { "No" } else { "Yes" });
            if hide && on(v, "hide") {
                return vec![t(""), t(if s(v, "type") == "Home" { "Home" } else { "Private place" }), t(""), t(""), t(s(v, "type")), t(""), t(""), t(""), yes];
            }
            vec![t(s(v, "num")), t(s(v, "name")), t(s(v, "coName")), t(s(v, "addr")), t(s(v, "type")), num(v, "lat"), num(v, "lng"), t(s(v, "note")), yes]
        })
        .collect();
    Table { cols, rows, total: None }
}
