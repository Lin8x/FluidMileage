//! Small helpers: reading JSON arguments, local dates, distances.

use chrono::{Datelike, Local, NaiveDate, NaiveDateTime, TimeZone, Timelike};
use serde_json::Value;

pub type Res<T> = Result<T, String>;

pub fn e<E: std::fmt::Display>(x: E) -> String {
    x.to_string()
}

pub const MI_KM: f64 = 1.609344;
pub const DAY_MS: i64 = 86_400_000;

/// Trimmed text, or "" when the field is missing.
pub fn s<'a>(v: &'a Value, k: &str) -> &'a str {
    v[k].as_str().unwrap_or("").trim()
}
/// A number, also when it was typed into a text box ("12.5" or "12,5").
pub fn n(v: &Value, k: &str) -> Option<f64> {
    match &v[k] {
        Value::Number(x) => x.as_f64(),
        Value::String(t) => parse_num(t),
        _ => None,
    }
    .filter(|x| x.is_finite())
}
pub fn i(v: &Value, k: &str) -> Option<i64> {
    match &v[k] {
        Value::Number(x) => x.as_i64().or_else(|| x.as_f64().map(|f| f as i64)),
        Value::String(t) => t.trim().parse().ok(),
        _ => None,
    }
}
pub fn b(v: &Value, k: &str) -> bool {
    v[k].as_bool().unwrap_or(false)
}

/// Reads "1,234.5", "1.234,5", "12,5" and "12.5 mi".
pub fn parse_num(t: &str) -> Option<f64> {
    let t: String = t.trim().chars().take_while(|c| c.is_ascii_digit() || matches!(c, '.' | ',' | '-' | ' ' | '\u{a0}')).filter(|c| !c.is_whitespace()).collect();
    let t = match (t.rfind('.'), t.rfind(',')) {
        (Some(d), Some(c)) if c > d => t.replace('.', "").replace(',', "."),
        (Some(_), Some(_)) => t.replace(',', ""),
        // one comma followed by exactly three digits is a thousands mark, otherwise a decimal one
        (None, Some(c)) if t.matches(',').count() == 1 && t.len() - c - 1 != 3 => t.replace(',', "."),
        (None, Some(_)) => t.replace(',', ""),
        _ => t,
    };
    t.parse::<f64>().ok().filter(|x| x.is_finite())
}

/// Local calendar day, "08:05" and weekday (0 = Sunday) of a moment.
pub fn local(ms: i64) -> (String, String, i64) {
    let d = Local.timestamp_millis_opt(ms).single().unwrap_or_else(Local::now);
    (d.format("%Y-%m-%d").to_string(), d.format("%H:%M").to_string(), d.weekday().num_days_from_sunday() as i64)
}
pub fn date(day: &str) -> Res<NaiveDate> {
    NaiveDate::parse_from_str(day, "%Y-%m-%d").map_err(|_| "That is not a date".into())
}
pub fn add_days(day: &str, n: i64) -> Res<String> {
    Ok((date(day)? + chrono::Duration::days(n)).format("%Y-%m-%d").to_string())
}
/// The moment a local date and time happened. Times skipped by daylight saving move forward.
pub fn to_ms(day: &str, hm: &str) -> Res<i64> {
    let hm = if hm.len() >= 5 { &hm[..5] } else { "09:00" };
    let t = NaiveDateTime::parse_from_str(&format!("{day} {hm}"), "%Y-%m-%d %H:%M").map_err(|_| "That is not a date and time".to_string())?;
    Ok(Local.from_local_datetime(&t).earliest().or_else(|| Local.from_local_datetime(&(t + chrono::Duration::hours(1))).earliest()).ok_or("That is not a date and time")?.timestamp_millis())
}
pub fn now_ms() -> i64 {
    Local::now().timestamp_millis()
}

const MON: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
/// "Wed, Dec 30"
pub fn short_day(day: &str) -> String {
    date(day).map(|d| format!("{}, {} {}", d.format("%a"), MON[d.month0() as usize], d.day())).unwrap_or_default()
}
/// "Wednesday, December 30, 2026"
pub fn long_day(day: &str) -> String {
    date(day).map(|d| format!("{}, {} {}, {}", d.format("%A"), d.format("%B"), d.day(), d.year())).unwrap_or_default()
}
pub fn clock(hm: &str, h24: bool) -> String {
    let Ok(t) = chrono::NaiveTime::parse_from_str(hm, "%H:%M") else { return hm.into() };
    if h24 {
        return hm.into();
    }
    let (pm, h) = t.hour12();
    format!("{h}:{:02} {}", t.minute(), if pm { "PM" } else { "AM" })
}

/// Straight-line distance in meters.
pub fn meters(a: (f64, f64), b: (f64, f64)) -> f64 {
    let r = std::f64::consts::PI / 180.0;
    let h = ((b.0 - a.0) * r / 2.0).sin().powi(2) + (a.0 * r).cos() * (b.0 * r).cos() * ((b.1 - a.1) * r / 2.0).sin().powi(2);
    12_742_000.0 * h.sqrt().min(1.0).asin()
}
pub const M_MI: f64 = 1609.344;

/// 1234567.5 -> "1,234,567.5"
pub fn group(v: f64, d: usize) -> String {
    let t = format!("{:.*}", d, v.abs());
    let (a, b) = t.split_once('.').map(|(a, b)| (a, format!(".{b}"))).unwrap_or((&t, String::new()));
    let mut o = String::new();
    for (i, c) in a.chars().enumerate() {
        if i > 0 && (a.len() - i) % 3 == 0 {
            o.push(',');
        }
        o.push(c);
    }
    format!("{}{o}{b}", if v < 0.0 && t.chars().any(|c| c.is_ascii_digit() && c != '0') { "-" } else { "" })
}
pub fn round(v: f64, d: i32) -> f64 {
    let p = 10f64.powi(d);
    (v * p).round() / p
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn numbers_people_type() {
        for (t, v) in [("12.5", 12.5), ("12,5", 12.5), ("1,234", 1234.0), ("1,234.5", 1234.5), ("1.234,5", 1234.5), ("7.5 mi", 7.5)] {
            assert_eq!(parse_num(t), Some(v), "{t}");
        }
        assert_eq!(parse_num("abc"), None);
        assert_eq!(group(1234567.5, 1), "1,234,567.5");
        assert_eq!(group(999.0, 0), "999");
    }
    #[test]
    fn days_and_clocks() {
        assert_eq!(add_days("2026-12-31", 1).unwrap(), "2027-01-01");
        assert_eq!(long_day("2026-12-31"), "Thursday, December 31, 2026");
        assert_eq!(clock("13:05", false), "1:05 PM");
        let ms = to_ms("2026-07-04", "08:15").unwrap();
        assert_eq!(local(ms), ("2026-07-04".into(), "08:15".into(), 6));
    }
}
