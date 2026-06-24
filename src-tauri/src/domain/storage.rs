/// Persistance des transcriptions : JSON comme source de vérité + sync vers l'index SQLite.
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::domain::db::{self, DbPool};
use crate::domain::models::TranscriptionIndex;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Segment {
    pub speaker: String,
    pub start: f64,
    pub end: f64,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranscriptionRecord {
    pub id: String,
    pub date: DateTime<Utc>,
    pub duration_seconds: f64,
    pub audio_file: String,
    pub model: String,
    pub language: String,
    /// Mapping SPEAKER_XX → nom affiché local (null = non renommé)
    pub speakers: HashMap<String, Option<String>>,
    pub segments: Vec<Segment>,
    pub txt: String,
    pub markdown: String,
}

/// Métadonnées légères pour la liste (depuis l'index SQLite + JSON pour les speakers locaux)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranscriptionMeta {
    pub id: String,
    pub date: DateTime<Utc>,
    pub duration_seconds: f64,
    pub model: String,
    pub language: String,
    pub speaker_count: usize,
    pub speakers: HashMap<String, Option<String>>,
    pub project_id: Option<String>,
}

fn ensure_dir(dir: &Path) -> Result<(), String> {
    if !dir.exists() {
        fs::create_dir_all(dir)
            .map_err(|e| format!("Impossible de créer {}: {e}", dir.display()))?;
    }
    Ok(())
}

fn record_path(id: &str, dir: &Path) -> PathBuf {
    dir.join(format!("{id}.json"))
}

/// Liste les transcriptions depuis l'index SQLite + lecture légère des JSON pour les speakers locaux.
pub fn list(dir: &Path, pool: &DbPool) -> Result<Vec<TranscriptionMeta>, String> {
    ensure_dir(dir)?;
    let indexes = db::list_transcription_index(pool)?;
    let metas = indexes
        .into_iter()
        .filter_map(|idx| {
            let path = record_path(&idx.id, dir);
            let content = fs::read_to_string(&path).ok()?;
            let record: TranscriptionRecord = serde_json::from_str(&content).ok()?;
            Some(TranscriptionMeta {
                id: record.id,
                date: record.date,
                duration_seconds: record.duration_seconds,
                model: record.model,
                language: record.language,
                speaker_count: record.speakers.len(),
                speakers: record.speakers,
                project_id: idx.project_id,
            })
        })
        .collect();
    Ok(metas)
}

pub fn get(id: &str, dir: &Path) -> Result<TranscriptionRecord, String> {
    let path = record_path(id, dir);
    let content = fs::read_to_string(&path)
        .map_err(|e| format!("Transcription {id} introuvable: {e}"))?;
    serde_json::from_str(&content).map_err(|e| format!("JSON invalide pour {id}: {e}"))
}

/// Écrit le JSON et met à jour l'index SQLite.
pub fn save(record: &TranscriptionRecord, dir: &Path, pool: &DbPool) -> Result<(), String> {
    ensure_dir(dir)?;
    let path = record_path(&record.id, dir);
    let content = serde_json::to_string_pretty(record)
        .map_err(|e| format!("Erreur sérialisation: {e}"))?;
    fs::write(&path, content).map_err(|e| format!("Erreur écriture {}: {e}", path.display()))?;

    let idx = TranscriptionIndex {
        id: record.id.clone(),
        project_id: None,
        date: record.date.to_rfc3339(),
        duration_seconds: record.duration_seconds,
        model: record.model.clone(),
        language: record.language.clone(),
        indexed_at: Utc::now().to_rfc3339(),
    };
    db::upsert_transcription_index(pool, &idx)?;

    // Initialise les lignes transcription_speakers pour chaque label
    let labels: Vec<String> = record.speakers.keys().cloned().collect();
    db::init_transcription_speakers(pool, &record.id, &labels)?;

    Ok(())
}

pub fn update_speakers(
    id: &str,
    speakers: HashMap<String, Option<String>>,
    dir: &Path,
) -> Result<(), String> {
    let mut record = get(id, dir)?;
    for (key, val) in speakers {
        record.speakers.insert(key, val);
    }
    let path = record_path(&record.id, dir);
    let content = serde_json::to_string_pretty(&record)
        .map_err(|e| format!("Erreur sérialisation: {e}"))?;
    fs::write(&path, content).map_err(|e| format!("Erreur écriture {}: {e}", path.display()))
}

/// Supprime le JSON et l'entrée dans l'index SQLite (cascade sur transcription_speakers).
pub fn delete(id: &str, dir: &Path, pool: &DbPool) -> Result<(), String> {
    let path = record_path(id, dir);
    fs::remove_file(&path).map_err(|e| format!("Erreur suppression {id}: {e}"))?;
    db::delete_transcription_index(pool, id)?;
    Ok(())
}

/// Indexe les JSON présents dans le dossier qui ne sont pas encore dans l'index SQLite.
pub fn sync_json_to_index(pool: &DbPool, dir: &Path) -> Result<usize, String> {
    ensure_dir(dir)?;
    let existing_ids = db::indexed_ids(pool)?;
    let existing: std::collections::HashSet<String> = existing_ids.into_iter().collect();

    let entries = fs::read_dir(dir)
        .map_err(|e| format!("Erreur lecture répertoire: {e}"))?;

    let mut count = 0;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let stem = match path.file_stem().and_then(|s| s.to_str()) {
            Some(s) => s.to_string(),
            None => continue,
        };
        if existing.contains(&stem) {
            continue;
        }
        // Indexer ce JSON
        let content = match fs::read_to_string(&path) {
            Ok(c) => c,
            Err(_) => continue,
        };
        let record: TranscriptionRecord = match serde_json::from_str(&content) {
            Ok(r) => r,
            Err(_) => continue,
        };
        let idx = TranscriptionIndex {
            id: record.id.clone(),
            project_id: None,
            date: record.date.to_rfc3339(),
            duration_seconds: record.duration_seconds,
            model: record.model.clone(),
            language: record.language.clone(),
            indexed_at: Utc::now().to_rfc3339(),
        };
        if db::upsert_transcription_index(pool, &idx).is_ok() {
            let labels: Vec<String> = record.speakers.keys().cloned().collect();
            let _ = db::init_transcription_speakers(pool, &record.id, &labels);
            count += 1;
        }
    }
    Ok(count)
}
