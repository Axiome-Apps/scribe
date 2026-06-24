/// Commandes Tauri pour la transcription et l'historique.
use std::path::PathBuf;

use tauri::{AppHandle, State};

use crate::commands::recording::AppState;
use crate::commands::settings::{load_settings, transcriptions_dir};
use crate::domain::db::DbPool;
use crate::domain::state::RecorderStatus;
use crate::domain::storage::{self, TranscriptionMeta, TranscriptionRecord};
use crate::domain::transcriber::{self, TranscribeOptions};

/// Cherche le Python à utiliser : venv python local (src-tauri/python/) → venv ~/.scribe → python3.
fn resolve_python() -> PathBuf {
    let python_venv = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("python")
        .join(".venv")
        .join("bin")
        .join("python");
    if python_venv.exists() {
        return python_venv;
    }
    if let Some(home) = dirs_next::home_dir() {
        let venv = home.join(".scribe").join(".venv").join("bin").join("python");
        if venv.exists() {
            return venv;
        }
    }
    PathBuf::from("python3")
}

/// Cherche le répertoire contenant transcribe_cli.py.
fn resolve_script_dir(app: &AppHandle) -> PathBuf {
    #[cfg(debug_assertions)]
    {
        let _ = app;
        return PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("python");
    }
    #[cfg(not(debug_assertions))]
    {
        if let Ok(res) = app.path().resource_dir() {
            return res.join("python");
        }
        PathBuf::from(".")
    }
}

#[tauri::command]
pub async fn transcribe(
    app: AppHandle,
    model: String,
    language: String,
    num_speakers: Option<u32>,
    project_id: Option<String>,
    state: State<'_, AppState>,
    pool: State<'_, DbPool>,
) -> Result<String, String> {
    let (audio_path, settings) = {
        let mut s = state.lock().unwrap();
        let audio = s
            .pending_audio
            .take()
            .ok_or("Aucun audio en attente de transcription")?;
        s.status = RecorderStatus::Transcribing;
        (audio, load_settings())
    };

    let hf_token = if settings.hf_token.is_empty() {
        std::env::var("HF_TOKEN").map_err(|_| "HF_TOKEN non configuré (settings ou .env)")?
    } else {
        settings.hf_token
    };

    let transcriptions_dir = transcriptions_dir();
    let opts = TranscribeOptions {
        audio_path: audio_path.clone(),
        model,
        language,
        num_speakers,
        hf_token,
        python_path: resolve_python(),
        project_root: resolve_script_dir(&app),
        transcriptions_dir: transcriptions_dir.clone(),
    };

    let pool_inner = pool.inner().clone();
    let app_clone = app.clone();
    let result = tokio::task::spawn_blocking(move || {
        transcriber::run(&app_clone, opts, &pool_inner)
    })
    .await
    .map_err(|e| format!("Erreur thread transcription: {e}"))?;

    {
        let mut s = state.lock().unwrap();
        s.status = RecorderStatus::Idle;
    }

    let record = result?;

    // Assigne le projet si fourni
    if let Some(pid) = project_id {
        if !pid.is_empty() {
            crate::domain::db::assign_project(&pool, &record.id, Some(&pid))?;
        }
    }

    // Nettoyage du WAV temporaire
    let _ = std::fs::remove_file(&audio_path);

    Ok(record.id)
}

#[tauri::command]
pub fn import_transcription(
    record: TranscriptionRecord,
    pool: State<'_, DbPool>,
) -> Result<String, String> {
    let id = record.id.clone();
    storage::save(&record, &transcriptions_dir(), &pool)?;
    Ok(id)
}

#[tauri::command]
pub fn list_transcriptions(pool: State<'_, DbPool>) -> Result<Vec<TranscriptionMeta>, String> {
    storage::list(&transcriptions_dir(), &pool)
}

#[tauri::command]
pub fn get_transcription(id: String) -> Result<TranscriptionRecord, String> {
    storage::get(&id, &transcriptions_dir())
}

#[tauri::command]
pub fn delete_transcription(id: String, pool: State<'_, DbPool>) -> Result<(), String> {
    storage::delete(&id, &transcriptions_dir(), &pool)
}
