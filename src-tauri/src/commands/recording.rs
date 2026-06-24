/// Commandes Tauri pour l'enregistrement audio.
use std::sync::Mutex;

use tauri::{AppHandle, Manager, State};

use crate::domain::recorder::AudioSources;
use crate::domain::state::{AppStateInner, RecorderStatus};

pub type AppState = Mutex<AppStateInner>;

fn new_wav_path(app: &AppHandle) -> Result<String, String> {
    let dir = app
        .path()
        .app_cache_dir()
        .map_err(|e| format!("app_cache_dir indisponible: {e}"))?
        .join("tmp");
    std::fs::create_dir_all(&dir)
        .map_err(|e| format!("Impossible de créer le répertoire tmp: {e}"))?;
    let ts = chrono::Utc::now().format("%Y%m%d_%H%M%S");
    Ok(dir.join(format!("{ts}.wav")).to_string_lossy().to_string())
}

#[derive(serde::Serialize)]
pub struct StatusResponse {
    pub status: String,
    pub current_id: Option<String>,
}

#[tauri::command]
pub fn get_status(state: State<'_, AppState>) -> StatusResponse {
    let s = state.lock().unwrap();
    StatusResponse {
        status: match s.status {
            RecorderStatus::Idle => "idle".into(),
            RecorderStatus::Recording => "recording".into(),
            RecorderStatus::Transcribing => "transcribing".into(),
        },
        current_id: s.current_id.clone(),
    }
}

#[tauri::command]
pub fn start_recording(
    app: AppHandle,
    state: State<'_, AppState>,
    system: bool,
    mic: bool,
) -> Result<(), String> {
    let mut s = state.lock().unwrap();
    if s.status != RecorderStatus::Idle {
        return Err("Un enregistrement ou une transcription est déjà en cours".into());
    }
    s.recorder.start(AudioSources { system, mic }, app)?;
    s.status = RecorderStatus::Recording;
    Ok(())
}

#[tauri::command]
pub fn start_monitor(
    app: AppHandle,
    state: State<'_, AppState>,
    system: bool,
    mic: bool,
) -> Result<(), String> {
    let mut s = state.lock().unwrap();
    s.recorder.start_monitor(AudioSources { system, mic }, app)
}

#[tauri::command]
pub fn stop_monitor(state: State<'_, AppState>) -> Result<(), String> {
    let mut s = state.lock().unwrap();
    s.recorder.stop_monitor();
    Ok(())
}

#[tauri::command]
pub fn stop_recording(app: AppHandle, state: State<'_, AppState>) -> Result<String, String> {
    let wav_path = new_wav_path(&app)?;
    let mut s = state.lock().unwrap();
    if s.status != RecorderStatus::Recording {
        return Err("Aucun enregistrement en cours".into());
    }
    s.recorder.stop(&wav_path)?;
    s.status = RecorderStatus::Idle;
    s.pending_audio = Some(wav_path.clone());
    Ok(wav_path)
}
