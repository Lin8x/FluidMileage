fn main() {
    // The window never talks to this plugin itself, so it has no commands to allow.
    tauri_plugin::Builder::new(&[]).android_path("android").build();
}
