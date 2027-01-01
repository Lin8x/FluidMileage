//! The FluidMileage app around the web page: the encrypted database, files, the internet and updates.
//! The page can only call the commands listed in `run`.

mod key;
mod net;
mod phone;
mod update;

use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{AppHandle, Manager, State};

/// Where the drives are kept. `FLUIDMILEAGE_DATA` lets tests and work on the app use another folder.
pub fn data_dir(app: &AppHandle) -> Result<PathBuf, String> {
    match std::env::var_os("FLUIDMILEAGE_DATA") {
        Some(d) if cfg!(desktop) => Ok(d.into()),
        _ => app.path().app_data_dir().map_err(|e| e.to_string()),
    }
}

#[derive(Default)]
struct Core(Mutex<Option<fluidmileage_core::App>>);

/// Runs one core command. The database opens on the first one, so a locked keyring can be tried again.
#[tauri::command(async)]
fn core(app: AppHandle, state: State<'_, Core>, cmd: String, args: String) -> String {
    let mut c = state.0.lock().unwrap_or_else(|e| e.into_inner());
    if c.is_none() {
        let open = || {
            let dir = data_dir(&app)?;
            std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
            fluidmileage_core::App::open(&dir, &key::get(&app, &dir)?)
        };
        match open() {
            Ok(x) => *c = Some(x),
            Err(e) => return serde_json::json!({ "err": e }).to_string(),
        }
    }
    c.as_mut().expect("just opened").call_json(&cmd, &args)
}

/// Asks where to save, then saves. False when the person changed their mind.
#[tauri::command(async)]
fn save_file(app: AppHandle, name: String, data: String, mime: String) -> Result<bool, String> {
    #[cfg(target_os = "android")]
    {
        use fmnative::NativeExt;
        Ok(app.native().call("saveFile", serde_json::json!({"name": name, "data": data, "mime": mime}))?["ok"] == true)
    }
    #[cfg(not(target_os = "android"))]
    {
        use base64::{engine::general_purpose::STANDARD, Engine};
        use tauri_plugin_dialog::DialogExt;
        let _ = mime;
        let b = STANDARD.decode(data).map_err(|e| e.to_string())?;
        let ext = name.rsplit('.').next().unwrap_or("").to_string();
        let mut d = app.dialog().file().set_file_name(&name).add_filter(ext.to_uppercase(), &[&ext]);
        if let Some(w) = app.get_webview_window("main") {
            d = d.set_parent(&w);
        }
        let Some(p) = d.blocking_save_file() else { return Ok(false) };
        std::fs::write(p.into_path().map_err(|e| e.to_string())?, b).map_err(|e| e.to_string())?;
        Ok(true)
    }
}

/// Opens Google Maps or our own pages in the browser. Nothing else.
#[tauri::command(async)]
fn open_url(app: AppHandle, url: String) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    if !["https://www.google.com/maps/", "https://github.com/Lin8x/FluidMileage"].iter().any(|x| url.starts_with(x)) {
        return Err("This link is not allowed".into());
    }
    app.opener().open_url(url, None::<&str>).map_err(|e| e.to_string())
}

/// A reminder on a computer, while the app is open.
#[tauri::command(async)]
fn notify(app: AppHandle, title: String, body: String) -> Result<(), String> {
    #[cfg(desktop)]
    {
        use tauri_plugin_notification::NotificationExt;
        app.notification().builder().title(title).body(body).show().map_err(|e| e.to_string())
    }
    #[cfg(mobile)]
    {
        let _ = (app, title, body);
        Ok(())
    }
}

/// WebKit asks the app before it gives the page a location. Say yes: the page only asks after
/// someone taps a button for it, and the system can still say no.
#[cfg(target_os = "linux")]
fn allow_location(app: &tauri::App) {
    use webkit2gtk::{glib::prelude::Cast, GeolocationPermissionRequest, PermissionRequestExt, WebViewExt};
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.with_webview(|v| {
            v.inner().connect_permission_request(|_, r| {
                let yes = r.downcast_ref::<GeolocationPermissionRequest>().is_some();
                if yes {
                    r.allow()
                } else {
                    r.deny()
                }
                true
            });
        });
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut b = tauri::Builder::default();
    #[cfg(desktop)]
    {
        // Two windows on one database would undo each other's work, so a second start shows the first.
        if std::env::var_os("FLUIDMILEAGE_DATA").is_none() {
            b = b.plugin(tauri_plugin_single_instance::init(|app, _, _| {
                if let Some(w) = app.get_webview_window("main") {
                    let _ = w.unminimize();
                    let _ = w.set_focus();
                }
            }));
        }
        b = b.plugin(tauri_plugin_dialog::init()).plugin(tauri_plugin_notification::init()).plugin(tauri_plugin_updater::Builder::new().build());
    }
    b = b.plugin(tauri_plugin_opener::init()).plugin(fmnative::init());
    b.manage(Core::default())
        .setup(|app| {
            update::finish_pending(app.handle());
            #[cfg(target_os = "linux")]
            allow_location(app);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            core,
            save_file,
            open_url,
            notify,
            net::geocode,
            net::reverse,
            net::tile,
            net::fx,
            phone::track_access,
            phone::track_ask,
            phone::track_start,
            phone::track_stop,
            phone::track_points,
            phone::track_done,
            phone::where_am_i,
            phone::remind_at,
            phone::notify_ask,
            phone::battery_ask,
            phone::share_file,
            phone::bars,
            phone::text_scale,
            update::install_info,
            update::update_check,
            update::update_install,
            update::self_verify,
        ])
        .run(tauri::generate_context!())
        .expect("error while running FluidMileage");
}
