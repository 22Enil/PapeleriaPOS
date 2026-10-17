mod auth;
mod db;

use std::sync::Mutex;

use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let conn = db::init(&app.handle())?;

            app.manage(auth::AppState {
                db: Mutex::new(conn),
                session: Mutex::new(None),
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            auth::login,
            auth::get_session,
            auth::logout
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
