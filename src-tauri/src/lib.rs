// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
use tauri_plugin_opener::OpenerExt;



#[tauri::command]
fn spotify_login(app: tauri::AppHandle) {
    let redirect_url = "http://127.0.0.1:1420/callback";

    let url = format!("https://accounts.spotify.com/authorize?client_id={}&response_type=code&redirect_uri={}",
        client_id,
        redirect_url,
    );

    app.opener().open_url(&url, None::<&str>).unwrap();
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![spotify_login])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
