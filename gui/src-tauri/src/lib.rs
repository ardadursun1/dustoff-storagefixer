mod commands;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(commands::ScanState::default())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            commands::get_config,
            commands::save_config,
            commands::get_default_path,
            commands::get_quick_paths,
            commands::reveal_in_explorer,
            commands::cancel_scan,
            commands::analyze_dir,
            commands::scan_artifacts,
            commands::scan_large_files,
            commands::scan_duplicates,
            commands::delete_paths,
            commands::delete_analyzed_paths,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
