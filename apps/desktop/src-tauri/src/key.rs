//! The key that locks the database: 32 random bytes, kept by the system's password store
//! (Windows Credential Manager, the Linux keyring, Android Keystore). Made once, on the first start.

use std::path::Path;
use tauri::AppHandle;

fn fresh() -> Result<String, String> {
    let mut b = [0u8; 32];
    getrandom::fill(&mut b).map_err(|e| e.to_string())?;
    Ok(hex::encode(b))
}
const LOST: &str = "The key for your drives is not in this device's password store. If your keyring is locked, unlock it and try again.";

#[cfg(target_os = "android")]
pub fn get(app: &AppHandle, dir: &Path) -> Result<String, String> {
    use fmnative::NativeExt;
    let old = app.native().text("keyGet")?;
    if !old.is_empty() {
        return Ok(old);
    }
    if dir.join("fluidmileage.db").exists() {
        return Err(LOST.into());
    }
    let k = fresh()?;
    app.native().call("keyPut", serde_json::json!({ "value": k }))?;
    Ok(k)
}

/// Linux computers without a keyring get a key file that only this user can read.
#[cfg(not(target_os = "android"))]
pub fn get(_app: &AppHandle, dir: &Path) -> Result<String, String> {
    let file = dir.join("key");
    if let Ok(k) = std::fs::read_to_string(&file) {
        return Ok(k.trim().to_string());
    }
    // Work on the app itself never touches the key of the installed app.
    let name = if std::env::var_os("FLUIDMILEAGE_DATA").is_some() { dir.to_string_lossy().to_string() } else { "database".into() };
    let entry = keyring::Entry::new("io.github.lin8x.fluidmileage", &name);
    if let Some(k) = entry.as_ref().ok().and_then(|e| e.get_password().ok()) {
        return Ok(k);
    }
    if dir.join("fluidmileage.db").exists() {
        return Err(LOST.into());
    }
    let k = fresh()?;
    // Read it back: some systems say yes and then forget.
    if entry.is_ok_and(|e| e.set_password(&k).is_ok() && e.get_password().is_ok_and(|x| x == k)) {
        return Ok(k);
    }
    write_private(&file, &k)?;
    Ok(k)
}
#[cfg(not(target_os = "android"))]
fn write_private(file: &Path, k: &str) -> Result<(), String> {
    use std::io::Write;
    let mut o = std::fs::OpenOptions::new();
    o.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
    let mut f = o.open(file).map_err(|e| e.to_string())?;
    f.write_all(k.as_bytes()).and_then(|_| f.sync_all()).map_err(|e| e.to_string())
}
