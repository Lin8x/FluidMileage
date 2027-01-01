//! The phone's side of the app. On Android `call` runs a method of `NativePlugin.kt`;
//! on a computer there is nothing to call.

use serde_json::Value;
use tauri::plugin::{Builder, TauriPlugin};
use tauri::{Manager, Runtime};

pub struct Native<R: Runtime>(#[allow(dead_code)] Handle<R>);

#[cfg(target_os = "android")]
type Handle<R> = tauri::plugin::PluginHandle<R>;
#[cfg(not(target_os = "android"))]
type Handle<R> = std::marker::PhantomData<fn() -> R>;

impl<R: Runtime> Native<R> {
    #[cfg(target_os = "android")]
    pub fn call(&self, method: &str, args: Value) -> Result<Value, String> {
        self.0.run_mobile_plugin(method, args).map_err(|e| e.to_string())
    }
    #[cfg(not(target_os = "android"))]
    pub fn call(&self, method: &str, _args: Value) -> Result<Value, String> {
        Err(format!("{method} only works on a phone"))
    }
    /// The one text a method answers with.
    pub fn text(&self, method: &str) -> Result<String, String> {
        Ok(self.call(method, Value::Null)?["value"].as_str().unwrap_or("").to_string())
    }
}

pub trait NativeExt<R: Runtime> {
    fn native(&self) -> &Native<R>;
}
impl<R: Runtime, T: Manager<R>> NativeExt<R> for T {
    fn native(&self) -> &Native<R> {
        self.state::<Native<R>>().inner()
    }
}

pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("fmnative")
        .setup(|app, _api| {
            #[cfg(target_os = "android")]
            let h = _api.register_android_plugin("io.github.lin8x.fluidmileage.fmnative", "NativePlugin")?;
            #[cfg(not(target_os = "android"))]
            let h = std::marker::PhantomData;
            app.manage(Native::<R>(h));
            Ok(())
        })
        .build()
}
