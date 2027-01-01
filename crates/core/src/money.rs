//! Published mileage rates and exchange rates. Everything here is a guess for the person, never advice.

use crate::util::*;
use serde_json::Value;
use std::collections::BTreeMap;

pub struct Rate {
    pub cur: &'static str,
    /// true when the rate is for each kilometer
    pub km: bool,
    /// (from this day, pay up to the cap, pay after the cap)
    pub steps: &'static [(&'static str, f64, f64)],
    /// distance in a year where the second number starts; 0 means there is no cap
    pub cap: f64,
    /// month and day the tax year starts
    pub year: &'static str,
}
/// Checked on 31 December 2026 against irs.gov, gov.uk, canada.ca and ato.gov.au.
/// A drive uses the rate of the day it was driven.
pub fn rate(id: &str) -> Option<Rate> {
    Some(match id {
        "us" => Rate { cur: "USD", km: false, steps: &[("2025-01-01", 0.70, 0.70), ("2026-01-01", 0.725, 0.725), ("2026-07-01", 0.76, 0.76), ("2027-01-01", 0.765, 0.765)], cap: 0.0, year: "01-01" },
        "uk" => Rate { cur: "GBP", km: false, steps: &[("2011-04-06", 0.45, 0.25), ("2026-04-06", 0.55, 0.25)], cap: 10000.0, year: "04-06" },
        "ca" => Rate { cur: "CAD", km: true, steps: &[("2025-01-01", 0.72, 0.66), ("2026-01-01", 0.73, 0.67), ("2027-01-01", 0.77, 0.71)], cap: 5000.0, year: "01-01" },
        // Australia stops paying after 5,000 km
        "au" => Rate { cur: "AUD", km: true, steps: &[("2024-07-01", 0.88, 0.0), ("2026-07-01", 0.91, 0.0)], cap: 5000.0, year: "07-01" },
        _ => return None,
    })
}
pub fn step<'a>(r: &'a Rate, day: &str) -> &'a (&'static str, f64, f64) {
    r.steps.iter().rev().find(|s| s.0 <= day).unwrap_or(&r.steps[0])
}

/// Units of each currency for one euro. Replaced by the European Central Bank's daily list when there is internet.
pub type Fx = BTreeMap<String, f64>;
pub const FX_BUILT_IN_DAY: &str = "2026-12-31";
pub fn fx_built_in() -> Fx {
    // approximate, per US dollar
    let usd = [
        ("USD", 1.0),
        ("EUR", 0.86),
        ("GBP", 0.75),
        ("CAD", 1.38),
        ("AUD", 1.51),
        ("NZD", 1.71),
        ("CHF", 0.8),
        ("JPY", 152.0),
        ("CNY", 7.1),
        ("INR", 88.0),
        ("MXN", 18.4),
        ("BRL", 5.4),
        ("SEK", 9.5),
        ("NOK", 10.1),
        ("DKK", 6.4),
        ("PLN", 3.65),
        ("CZK", 21.0),
        ("HUF", 336.0),
        ("RON", 4.4),
        ("TRY", 42.0),
        ("ZAR", 17.4),
        ("NGN", 1460.0),
        ("KES", 129.0),
        ("AED", 3.67),
        ("SAR", 3.75),
        ("ILS", 3.3),
        ("SGD", 1.29),
        ("HKD", 7.8),
        ("KRW", 1410.0),
        ("THB", 32.5),
        ("PHP", 58.0),
        ("IDR", 16600.0),
        ("MYR", 4.2),
    ];
    usd.iter().map(|(c, v)| (c.to_string(), v / 0.86)).collect()
}
pub fn fx_load(v: Option<&str>) -> Fx {
    let mut m = fx_built_in();
    if let Some(Value::Object(o)) = v.and_then(|t| serde_json::from_str(t).ok()) {
        m.extend(o.into_iter().filter_map(|(k, v)| Some((k, v.as_f64().filter(|x| *x > 0.0)?))));
    }
    m
}
/// Reads the ECB's "eurofxref-daily.xml". Returns the day and the rates.
pub fn fx_parse(xml: &str) -> Res<(String, Fx)> {
    let attr = |line: &str, k: &str| {
        let a = line.find(&format!("{k}="))? + k.len() + 1;
        let q = line[a..].chars().next().filter(|c| matches!(c, '\'' | '"'))?;
        line[a + 1..].split(q).next().map(String::from)
    };
    let (mut day, mut m) = (String::new(), Fx::from([("EUR".to_string(), 1.0)]));
    for t in xml.split('<') {
        if let Some(d) = attr(t, "time") {
            day = d;
        }
        if let (Some(c), Some(r)) = (attr(t, "currency"), attr(t, "rate").and_then(|r| r.parse::<f64>().ok())) {
            if c.len() == 3 && r > 0.0 {
                m.insert(c, r);
            }
        }
    }
    date(&day)?;
    if m.len() < 10 {
        return Err("The exchange rate list was empty".into());
    }
    Ok((day, m))
}
/// None when we have no rate for one of the two.
pub fn convert(fx: &Fx, amt: f64, from: &str, to: &str) -> Option<f64> {
    if from == to || amt == 0.0 {
        return Some(amt);
    }
    Some(amt / fx.get(from)? * fx.get(to)?)
}

/// "$1,234.50". Currencies without cents have none.
pub fn cash(v: f64, cur: &str) -> String {
    let sym = match cur {
        "USD" => "$",
        "EUR" => "\u{20ac}",
        "GBP" => "\u{a3}",
        "JPY" => "\u{a5}",
        "CAD" => "CA$",
        "AUD" => "A$",
        "NZD" => "NZ$",
        "MXN" => "MX$",
        "INR" => "\u{20b9}",
        "KRW" => "\u{20a9}",
        "BRL" => "R$",
        "ILS" => "\u{20aa}",
        _ => "",
    };
    let d = if matches!(cur, "JPY" | "KRW" | "VND" | "CLP" | "ISK" | "UGX" | "XAF" | "XOF" | "PYG" | "RWF") { 0 } else { 2 };
    if sym.is_empty() {
        format!("{} {cur}", group(v, d))
    } else {
        format!("{sym}{}", group(v, d))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_drive_uses_the_rate_of_its_day() {
        let r = rate("us").unwrap();
        assert_eq!(step(&r, "2026-06-30").1, 0.725);
        assert_eq!(step(&r, "2026-07-01").1, 0.76);
        assert_eq!(step(&r, "2027-03-01").1, 0.765);
        assert_eq!(step(&r, "1999-01-01").1, 0.70);
    }
    #[test]
    fn reads_the_ecb_list() {
        let cubes: String = ["USD", "JPY", "GBP", "SEK", "CHF", "CAD", "AUD", "NZD", "PLN", "HUF"].iter().map(|c| format!("<Cube currency='{c}' rate='1.5'/>")).collect();
        let (d, m) = fx_parse(&format!("<gesmes><Cube><Cube time='2026-12-30'>{cubes}</Cube></Cube></gesmes>")).unwrap();
        assert_eq!((d.as_str(), m["USD"], m["EUR"]), ("2026-12-30", 1.5, 1.0));
        assert!(fx_parse("<html>error</html>").is_err());
        assert_eq!(convert(&m, 3.0, "USD", "EUR"), Some(2.0));
        assert_eq!(convert(&m, 3.0, "XXX", "EUR"), None);
    }
    #[test]
    fn money_text() {
        assert_eq!(cash(1234.5, "USD"), "$1,234.50");
        assert_eq!(cash(1234.5, "JPY"), "\u{a5}1,234");
        assert_eq!(cash(12.0, "SEK"), "12.00 SEK");
    }
}
