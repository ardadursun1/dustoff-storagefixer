mod commands;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            commands::get_default_path,
            commands::analyze_dir,
            commands::scan_artifacts,
            commands::scan_large_files,
            commands::delete_paths,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
