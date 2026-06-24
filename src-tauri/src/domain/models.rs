/// Structs pour les entités cross-transcription (projets, speakers globaux) et l'index SQLite.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entity {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub color: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub color: Option<String>,
    pub entity_id: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Speaker {
    pub id: String,
    pub name: String,
    pub avatar_color: Option<String>,
    pub entity_id: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

/// Métadonnées légères d'une transcription stockées dans l'index SQLite.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranscriptionIndex {
    pub id: String,
    pub project_id: Option<String>,
    pub date: String,
    pub duration_seconds: f64,
    pub model: String,
    pub language: String,
    pub indexed_at: String,
}

/// Lien entre un label SPEAKER_XX (local à une transcription) et un speaker global.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranscriptionSpeaker {
    pub transcription_id: String,
    pub label: String,
    pub speaker_id: Option<String>,
    /// Couleur de l'entité du speaker global lié (si présente).
    pub entity_color: Option<String>,
}
