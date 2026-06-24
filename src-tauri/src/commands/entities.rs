/// Commandes Tauri pour la gestion des entités (clients/organisations).
use chrono::Utc;
use tauri::State;
use uuid::Uuid;

use crate::domain::db::{self, DbPool};
use crate::domain::models::{Entity, Project, Speaker};

#[tauri::command]
pub fn list_entities(pool: State<'_, DbPool>) -> Result<Vec<Entity>, String> {
    db::list_entities(&pool)
}

#[tauri::command]
pub fn get_entity(pool: State<'_, DbPool>, id: String) -> Result<Entity, String> {
    db::get_entity(&pool, &id)
}

#[tauri::command]
pub fn create_entity(
    pool: State<'_, DbPool>,
    name: String,
    description: Option<String>,
    color: Option<String>,
) -> Result<Entity, String> {
    let now = Utc::now().to_rfc3339();
    let entity = Entity {
        id: Uuid::new_v4().to_string(),
        name,
        description,
        color,
        created_at: now.clone(),
        updated_at: now,
    };
    db::create_entity(&pool, &entity)?;
    Ok(entity)
}

#[tauri::command]
pub fn update_entity(
    pool: State<'_, DbPool>,
    id: String,
    name: String,
    description: Option<String>,
    color: Option<String>,
) -> Result<Entity, String> {
    let mut entity = db::get_entity(&pool, &id)?;
    entity.name = name;
    entity.description = description;
    entity.color = color;
    entity.updated_at = Utc::now().to_rfc3339();
    db::update_entity(&pool, &entity)?;
    Ok(entity)
}

#[tauri::command]
pub fn delete_entity(pool: State<'_, DbPool>, id: String) -> Result<(), String> {
    db::delete_entity(&pool, &id)
}

#[tauri::command]
pub fn list_projects_by_entity(
    pool: State<'_, DbPool>,
    entity_id: String,
) -> Result<Vec<Project>, String> {
    db::list_projects_by_entity(&pool, &entity_id)
}

#[tauri::command]
pub fn list_speakers_by_entity(
    pool: State<'_, DbPool>,
    entity_id: String,
) -> Result<Vec<Speaker>, String> {
    db::list_speakers_by_entity(&pool, &entity_id)
}
