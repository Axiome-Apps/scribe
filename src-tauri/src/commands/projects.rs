/// Commandes Tauri pour la gestion des projets.
use chrono::Utc;
use tauri::State;
use uuid::Uuid;

use crate::domain::db::{self, DbPool};
use crate::domain::models::{Project, TranscriptionIndex};

#[tauri::command]
pub fn list_projects(pool: State<'_, DbPool>) -> Result<Vec<Project>, String> {
    db::list_projects(&pool)
}

#[tauri::command]
pub fn get_project(pool: State<'_, DbPool>, id: String) -> Result<Project, String> {
    db::get_project(&pool, &id)
}

#[tauri::command]
pub fn create_project(
    pool: State<'_, DbPool>,
    name: String,
    description: Option<String>,
    color: Option<String>,
    entity_id: Option<String>,
) -> Result<Project, String> {
    let now = Utc::now().to_rfc3339();
    let project = Project {
        id: Uuid::new_v4().to_string(),
        name,
        description,
        color,
        entity_id,
        created_at: now.clone(),
        updated_at: now,
    };
    db::create_project(&pool, &project)?;
    Ok(project)
}

#[tauri::command]
pub fn update_project(
    pool: State<'_, DbPool>,
    id: String,
    name: String,
    description: Option<String>,
    color: Option<String>,
    entity_id: Option<String>,
) -> Result<Project, String> {
    let mut project = db::get_project(&pool, &id)?;
    project.name = name;
    project.description = description;
    project.color = color;
    project.entity_id = entity_id;
    project.updated_at = Utc::now().to_rfc3339();
    db::update_project(&pool, &project)?;
    Ok(project)
}

#[tauri::command]
pub fn delete_project(pool: State<'_, DbPool>, id: String) -> Result<(), String> {
    db::delete_project(&pool, &id)
}

#[tauri::command]
pub fn assign_project(
    pool: State<'_, DbPool>,
    transcription_id: String,
    project_id: Option<String>,
) -> Result<(), String> {
    db::assign_project(&pool, &transcription_id, project_id.as_deref())
}

#[tauri::command]
pub fn list_transcriptions_by_project(
    pool: State<'_, DbPool>,
    project_id: String,
) -> Result<Vec<TranscriptionIndex>, String> {
    db::list_transcriptions_by_project(&pool, &project_id)
}
