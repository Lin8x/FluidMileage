//! Everything FluidMileage asks the internet for, apart from updates: addresses, street pictures and
//! money rates. Nothing says who is asking, and nothing here runs unless a screen needs it.

use base64::{engine::general_purpose::STANDARD, Engine};
use std::time::{Duration, SystemTime};
use tauri::{AppHandle, Manager};

const PHOTON: &str = "https://photon.komoot.io";

pub fn client() -> &'static reqwest::Client {
    static C: std::sync::OnceLock<reqwest::Client> = std::sync::OnceLock::new();
    C.get_or_init(|| {
        reqwest::Client::builder()
            .user_agent(concat!("FluidMileage/", env!("CARGO_PKG_VERSION"), " (+https://github.com/Lin8x/FluidMileage)"))
            .https_only(true)
            .connect_timeout(Duration::from_secs(10))
            .build()
            .expect("http client")
    })
}
async fn get(url: reqwest::Url) -> Result<Vec<u8>, String> {
    let r = client().get(url).timeout(Duration::from_secs(20)).send().await.and_then(|r| r.error_for_status()).map_err(|e| e.without_url().to_string())?;
    Ok(r.bytes().await.map_err(|e| e.without_url().to_string())?.to_vec())
}
async fn text(url: &str, q: &[(&str, String)]) -> Result<String, String> {
    let url = reqwest::Url::parse_with_params(url, q).map_err(|e| e.to_string())?;
    String::from_utf8(get(url).await?).map_err(|e| e.to_string())
}

/// Addresses that match what someone is typing. The spot is rounded to about a kilometer by the page.
#[tauri::command]
pub async fn geocode(q: String, lat: Option<f64>, lng: Option<f64>) -> Result<String, String> {
    let mut a = vec![("q", q.chars().take(200).collect()), ("limit", "6".into())];
    if let (Some(x), Some(y)) = (lat, lng) {
        a.extend([("lat", x.to_string()), ("lon", y.to_string())]);
    }
    text(&format!("{PHOTON}/api/"), &a).await
}
/// The address of a spot.
#[tauri::command]
pub async fn reverse(lat: f64, lng: f64) -> Result<String, String> {
    text(&format!("{PHOTON}/reverse"), &[("lat", format!("{lat:.6}")), ("lon", format!("{lng:.6}")), ("limit", "1".into())]).await
}
/// One street picture from OpenStreetMap, kept on the device for a month.
#[tauri::command]
pub async fn tile(app: AppHandle, z: u32, x: u32, y: u32) -> Result<String, String> {
    if z > 18 || x >= 1 << z || y >= 1 << z {
        return Err("no such tile".into());
    }
    let dir = app.path().app_cache_dir().map_err(|e| e.to_string())?.join("tiles");
    let file = dir.join(format!("{z}-{x}-{y}.png"));
    let fresh = std::fs::metadata(&file).and_then(|m| m.modified()).is_ok_and(|t| SystemTime::now().duration_since(t).is_ok_and(|d| d < Duration::from_secs(30 * 86400)));
    if fresh {
        if let Ok(b) = std::fs::read(&file) {
            return Ok(STANDARD.encode(b));
        }
    }
    let b = get(format!("https://tile.openstreetmap.org/{z}/{x}/{y}.png").parse().map_err(|_| "bad address")?).await?;
    if !b.starts_with(b"\x89PNG") {
        return Err("not a picture".into());
    }
    let _ = std::fs::create_dir_all(&dir).and_then(|_| std::fs::write(&file, &b));
    Ok(STANDARD.encode(b))
}
/// Today's rates from the European Central Bank, looked up at most once a day.
#[tauri::command]
pub async fn fx(app: AppHandle) -> Result<Option<String>, String> {
    let dir = app.path().app_cache_dir().map_err(|e| e.to_string())?;
    let stamp = dir.join("rates-checked");
    if std::fs::metadata(&stamp).and_then(|m| m.modified()).is_ok_and(|t| t.elapsed().is_ok_and(|d| d < Duration::from_secs(20 * 3600))) {
        return Ok(None);
    }
    let t = text("https://www.ecb.europa.eu/stats/eurofxref/eurofxref-daily.xml", &[]).await?;
    let _ = std::fs::create_dir_all(&dir).and_then(|_| std::fs::write(&stamp, ""));
    Ok(Some(t))
}
