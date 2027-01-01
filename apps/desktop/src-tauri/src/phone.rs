//! Parts that only a phone has. On a computer these answer with an error, and the page never asks.

use fmnative::NativeExt;
use serde_json::{json, Value};
use tauri::AppHandle;

type R<T = Value> = Result<T, String>;

#[tauri::command(async)]
pub fn track_access(app: AppHandle) -> R {
    app.native().call("trackAccess", Value::Null)
}
#[tauri::command(async)]
pub fn track_ask(app: AppHandle) -> R {
    app.native().call("trackAsk", Value::Null)
}
#[tauri::command(async)]
pub fn track_start(app: AppHandle) -> R {
    app.native().call("trackStart", Value::Null)
}
#[tauri::command(async)]
pub fn track_stop(app: AppHandle) -> R {
    app.native().call("trackStop", Value::Null)
}
#[tauri::command(async)]
pub fn track_points(app: AppHandle) -> R {
    Ok(app.native().call("trackPoints", Value::Null)?["points"].take())
}
#[tauri::command(async)]
pub fn track_done(app: AppHandle, up_to: i64) -> R {
    app.native().call("trackDone", json!({ "upTo": up_to }))
}
#[tauri::command(async)]
pub fn where_am_i(app: AppHandle) -> R {
    let r = app.native().call("whereAmI", Value::Null)?;
    match r["why"].as_str() {
        Some(w) => Err(w.into()),
        None => Ok(r),
    }
}
#[tauri::command(async)]
pub fn remind_at(app: AppHandle, at: Vec<i64>, title: String, text: String, daily: bool) -> R {
    app.native().call("remindAt", json!({"at": at, "title": title, "text": text, "daily": daily}))
}
#[tauri::command(async)]
pub fn notify_ask(app: AppHandle) -> R {
    app.native().call("notifyAsk", Value::Null)
}
#[tauri::command(async)]
pub fn battery_ask(app: AppHandle) -> R {
    app.native().call("batteryAsk", Value::Null)
}
#[tauri::command(async)]
pub fn share_file(app: AppHandle, name: String, data: String, mime: String) -> R<bool> {
    Ok(app.native().call("shareFile", json!({"name": name, "data": data, "mime": mime}))?["ok"] == true)
}
/// Light or dark system bars.
#[tauri::command(async)]
pub fn bars(app: AppHandle, dark: bool) -> R {
    app.native().call("bars", json!({ "dark": dark }))
}
/// How big the person set the text in the phone's settings. 1 is normal.
#[tauri::command(async)]
pub fn text_scale(app: AppHandle) -> R<f64> {
    Ok(app.native().text("textScale")?.parse().unwrap_or(1.0))
}
