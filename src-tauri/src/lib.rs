pub mod academics;
pub mod api;
pub mod auth;
pub mod backup;
pub mod db;
pub mod enroll;
pub mod reports;
pub mod students;

#[cfg(feature = "desktop")]
mod desktop {
    use crate::api::{dispatch, AppState, Paths};
    use serde_json::Value;
    use tauri::{Manager, State};

    #[tauri::command]
    fn api(state: State<'_, AppState>, cmd: String, args: Option<Value>) -> Result<Value, String> {
        dispatch(&state, &cmd, &args.unwrap_or(Value::Null))
    }

    #[tauri::command]
    fn open_path(path: String) -> Result<(), String> {
        let p = std::path::PathBuf::from(&path);
        if !p.exists() {
            return Err("That folder doesn't exist.".into());
        }
        #[cfg(target_os = "windows")]
        let r = std::process::Command::new("explorer").arg(&p).spawn();
        #[cfg(target_os = "macos")]
        let r = std::process::Command::new("open").arg(&p).spawn();
        #[cfg(all(unix, not(target_os = "macos")))]
        let r = std::process::Command::new("xdg-open").arg(&p).spawn();
        r.map(|_| ()).map_err(|e| e.to_string())
    }

    pub fn run() {
        tauri::Builder::default()
            .plugin(tauri_plugin_single_instance::init(|app, _, _| {
                if let Some(w) = app.get_webview_window("main") {
                    let _ = w.unminimize();
                    let _ = w.show();
                    let _ = w.set_focus();
                }
            }))
            .plugin(tauri_plugin_dialog::init())
            .plugin(tauri_plugin_opener::init())
            .plugin(tauri_plugin_updater::Builder::new().build())
            .plugin(tauri_plugin_process::init())
            .setup(|app| {
                let dir = app.path().app_data_dir().expect("no app data folder");
                let state = AppState::open(Paths::in_dir(dir)).map_err(|e| Box::<dyn std::error::Error>::from(e))?;
                app.manage(state);
                Ok(())
            })
            .invoke_handler(tauri::generate_handler![api, open_path])
            .run(tauri::generate_context!())
            .expect("error while running Sijil");
    }
}

#[cfg(feature = "desktop")]
pub use desktop::run;
