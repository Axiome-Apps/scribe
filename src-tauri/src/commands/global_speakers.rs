/// Commandes Tauri pour la gestion des speakers globaux.
use chrono::Utc;
use tauri::State;
use uuid::Uuid;

use crate::domain::db::{self, DbPool};
use crate::domain::models::{Speaker, TranscriptionIndex};

#[tauri::command]
pub fn list_global_speakers(pool: State<'_, DbPool>) -> Result<Vec<Speaker>, String> {
    db::list_speakers(&pool)
}

#[tauri::command]
pub fn get_global_speaker(pool: State<'_, DbPool>, id: String) -> Result<Speaker, String> {
    db::get_speaker(&pool, &id)
}

#[tauri::command]
pub fn search_global_speakers(pool: State<'_, DbPool>, query: String) -> Result<Vec<Speaker>, String> {
    db::search_speakers(&pool, &query)
}

#[tauri::command]
pub fn create_global_speaker(
    pool: State<'_, DbPool>,
    name: String,
    avatar_color: Option<String>,
    entity_id: Option<String>,
) -> Result<Speaker, String> {
    let now = Utc::now().to_rfc3339();
    let speaker = Speaker {
        id: Uuid::new_v4().to_string(),
        name,
        avatar_color,
        entity_id,
        created_at: now.clone(),
        updated_at: now,
    };
    db::create_speaker(&pool, &speaker)?;
    Ok(speaker)
}

#[tauri::command]
pub fn update_global_speaker(
    pool: State<'_, DbPool>,
    id: String,
    name: String,
    avatar_color: Option<String>,
    entity_id: Option<String>,
) -> Result<Speaker, String> {
    let mut speaker = db::get_speaker(&pool, &id)?;
    speaker.name = name;
    speaker.avatar_color = avatar_color;
    speaker.entity_id = entity_id;
    speaker.updated_at = Utc::now().to_rfc3339();
    db::update_speaker(&pool, &speaker)?;
    Ok(speaker)
}

#[tauri::command]
pub fn delete_global_speaker(pool: State<'_, DbPool>, id: String) -> Result<(), String> {
    db::delete_speaker(&pool, &id)
}

/// Fusionne source dans target : transfère tous les liens, supprime source.
#[tauri::command]
pub fn merge_global_speakers(
    pool: State<'_, DbPool>,
    target_id: String,
    source_id: String,
) -> Result<(), String> {
    db::merge_speakers(&pool, &target_id, &source_id)
}

#[tauri::command]
pub fn list_transcriptions_by_speaker(
    pool: State<'_, DbPool>,
    speaker_id: String,
) -> Result<Vec<TranscriptionIndex>, String> {
    db::list_transcriptions_by_speaker(&pool, &speaker_id)
}
