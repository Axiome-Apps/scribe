/// Commandes Tauri pour le lien SPEAKER_XX ↔ speaker global + renommage local.
use std::collections::HashMap;

use tauri::State;

use crate::commands::settings::transcriptions_dir;
use crate::domain::db::{self, DbPool};
use crate::domain::models::TranscriptionSpeaker;
use crate::domain::storage;

/// Met à jour les noms locaux des speakers dans le JSON.
#[tauri::command]
pub fn update_speakers(
    id: String,
    speakers: HashMap<String, Option<String>>,
) -> Result<(), String> {
    storage::update_speakers(&id, speakers, &transcriptions_dir())
}

/// Lie un label SPEAKER_XX à un speaker global (ou délier si speaker_id = None).
#[tauri::command]
pub fn link_speaker(
    pool: State<'_, DbPool>,
    transcription_id: String,
    label: String,
    speaker_id: Option<String>,
) -> Result<(), String> {
    let ts = TranscriptionSpeaker {
        transcription_id,
        label,
        speaker_id,
        entity_color: None,
    };
    db::upsert_transcription_speaker(&pool, &ts)
}

/// Retourne les liens SPEAKER_XX → speaker global pour une transcription.
#[tauri::command]
pub fn get_transcription_speakers(
    pool: State<'_, DbPool>,
    transcription_id: String,
) -> Result<Vec<TranscriptionSpeaker>, String> {
    db::get_transcription_speakers(&pool, &transcription_id)
}
