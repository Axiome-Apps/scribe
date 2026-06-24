mod commands;
mod domain;
mod tray;

use std::sync::Mutex;
use tauri::Manager;
use domain::state::AppStateInner;
use domain::db::DbPool;

pub fn run() {
    // Init pool SQLite
    let db_path = commands::settings::db_path();
    if let Some(parent) = db_path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let pool: DbPool = domain::db::init_pool(&db_path)
        .expect("Impossible d'initialiser la base de données SQLite");

    // Sync des JSON existants vers l'index au démarrage
    let transcriptions_dir = commands::settings::transcriptions_dir();
    match domain::storage::sync_json_to_index(&pool, &transcriptions_dir) {
        Ok(n) if n > 0 => eprintln!("Sync: {n} transcription(s) indexée(s)"),
        Err(e) => eprintln!("Erreur sync index: {e}"),
        _ => {}
    }

    let app = tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_dialog::init())
        .manage(Mutex::new(AppStateInner::new()))
        .manage(pool)
        .invoke_handler(tauri::generate_handler![
            commands::recording::get_status,
            commands::recording::start_recording,
            commands::recording::stop_recording,
            commands::recording::start_monitor,
            commands::recording::stop_monitor,
            commands::transcription::transcribe,
            commands::transcription::import_transcription,
            commands::transcription::list_transcriptions,
            commands::transcription::get_transcription,
            commands::transcription::delete_transcription,
            commands::speakers::update_speakers,
            commands::speakers::link_speaker,
            commands::speakers::get_transcription_speakers,
            commands::settings::get_settings,
            commands::settings::save_settings,
            commands::projects::list_projects,
            commands::projects::get_project,
            commands::projects::create_project,
            commands::projects::update_project,
            commands::projects::delete_project,
            commands::projects::assign_project,
            commands::projects::list_transcriptions_by_project,
            commands::entities::list_entities,
            commands::entities::get_entity,
            commands::entities::create_entity,
            commands::entities::update_entity,
            commands::entities::delete_entity,
            commands::entities::list_projects_by_entity,
            commands::entities::list_speakers_by_entity,
            commands::global_speakers::list_global_speakers,
            commands::global_speakers::get_global_speaker,
            commands::global_speakers::search_global_speakers,
            commands::global_speakers::create_global_speaker,
            commands::global_speakers::update_global_speaker,
            commands::global_speakers::delete_global_speaker,
            commands::global_speakers::merge_global_speakers,
            commands::global_speakers::list_transcriptions_by_speaker,
        ])
        .build(tauri::generate_context!())
        .expect("Erreur build Tauri");

    app.run(|app_handle, event| {
        match event {
            tauri::RunEvent::Ready => {
                if let Err(e) = tray::setup(app_handle) {
                    eprintln!("Erreur init tray: {e}");
                }
            }
            tauri::RunEvent::WindowEvent {
                label,
                event: tauri::WindowEvent::CloseRequested { api, .. },
                ..
            } => {
                api.prevent_close();
                if let Some(win) = app_handle.get_webview_window(&label) {
                    let _ = win.hide();
                }
            }
            _ => {}
        }
    });
}
