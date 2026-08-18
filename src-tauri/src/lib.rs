// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
mod spotify;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    dotenvy::dotenv().ok();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![spotify::spotify_login])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
