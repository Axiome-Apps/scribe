/// Pool SQLite, migrations, schema, et fonctions repository.
/// Utilise rusqlite + r2d2 (synchrone, pas d'overhead async).
use std::path::Path;

use r2d2::Pool;
use r2d2_sqlite::SqliteConnectionManager;
use rusqlite::params;

use crate::domain::models::{Entity, Project, Speaker, TranscriptionIndex, TranscriptionSpeaker};

pub type DbPool = Pool<SqliteConnectionManager>;

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS entities (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    description TEXT,
    color TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS projects (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    description TEXT,
    color TEXT,
    entity_id TEXT REFERENCES entities(id) ON DELETE SET NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS speakers (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    avatar_color TEXT,
    entity_id TEXT REFERENCES entities(id) ON DELETE SET NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS transcription_index (
    id TEXT PRIMARY KEY,
    project_id TEXT REFERENCES projects(id) ON DELETE SET NULL,
    date TEXT NOT NULL,
    duration_seconds REAL NOT NULL DEFAULT 0,
    model TEXT NOT NULL,
    language TEXT NOT NULL,
    indexed_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_ti_project ON transcription_index(project_id);
CREATE INDEX IF NOT EXISTS idx_ti_date ON transcription_index(date DESC);

CREATE TABLE IF NOT EXISTS transcription_speakers (
    transcription_id TEXT NOT NULL
        REFERENCES transcription_index(id) ON DELETE CASCADE,
    label TEXT NOT NULL,
    speaker_id TEXT REFERENCES speakers(id) ON DELETE SET NULL,
    PRIMARY KEY (transcription_id, label)
);
CREATE INDEX IF NOT EXISTS idx_ts_speaker ON transcription_speakers(speaker_id);
";

/// Crée le pool SQLite et applique le schéma.
pub fn init_pool(db_path: &Path) -> Result<DbPool, String> {
    let manager = SqliteConnectionManager::file(db_path)
        .with_init(|conn| {
            // Active les foreign keys
            conn.execute_batch("PRAGMA foreign_keys = ON; PRAGMA journal_mode = WAL;")?;
            Ok(())
        });
    let pool = Pool::new(manager).map_err(|e| format!("Erreur création pool SQLite: {e}"))?;
    let conn = pool.get().map_err(|e| format!("Erreur connexion SQLite: {e}"))?;
    conn.execute_batch(SCHEMA).map_err(|e| format!("Erreur création schéma: {e}"))?;
    // Migration : ajout entity_id sur les tables existantes (ignoré si colonne déjà présente)
    let _ = conn.execute("ALTER TABLE projects ADD COLUMN entity_id TEXT REFERENCES entities(id) ON DELETE SET NULL", []);
    let _ = conn.execute("ALTER TABLE speakers ADD COLUMN entity_id TEXT REFERENCES entities(id) ON DELETE SET NULL", []);
    // Indexes entity_id (après migration pour garantir que la colonne existe)
    let _ = conn.execute_batch(
        "CREATE INDEX IF NOT EXISTS idx_projects_entity ON projects(entity_id);
         CREATE INDEX IF NOT EXISTS idx_speakers_entity ON speakers(entity_id);"
    );
    Ok(pool)
}

// ─── Projects ───────────────────────────────────────────────────────────────

pub fn list_projects(pool: &DbPool) -> Result<Vec<Project>, String> {
    let conn = pool.get().map_err(|e| format!("DB: {e}"))?;
    let mut stmt = conn
        .prepare("SELECT id, name, description, color, entity_id, created_at, updated_at FROM projects ORDER BY name")
        .map_err(|e| format!("DB: {e}"))?;
    let rows = stmt
        .query_map([], |row| {
            Ok(Project {
                id: row.get(0)?,
                name: row.get(1)?,
                description: row.get(2)?,
                color: row.get(3)?,
                entity_id: row.get(4)?,
                created_at: row.get(5)?,
                updated_at: row.get(6)?,
            })
        })
        .map_err(|e| format!("DB: {e}"))?;
    rows.map(|r| r.map_err(|e| format!("DB: {e}"))).collect()
}

pub fn get_project(pool: &DbPool, id: &str) -> Result<Project, String> {
    let conn = pool.get().map_err(|e| format!("DB: {e}"))?;
    conn.query_row(
        "SELECT id, name, description, color, entity_id, created_at, updated_at FROM projects WHERE id = ?1",
        params![id],
        |row| {
            Ok(Project {
                id: row.get(0)?,
                name: row.get(1)?,
                description: row.get(2)?,
                color: row.get(3)?,
                entity_id: row.get(4)?,
                created_at: row.get(5)?,
                updated_at: row.get(6)?,
            })
        },
    )
    .map_err(|e| format!("Projet {id} introuvable: {e}"))
}

pub fn create_project(pool: &DbPool, project: &Project) -> Result<(), String> {
    let conn = pool.get().map_err(|e| format!("DB: {e}"))?;
    conn.execute(
        "INSERT INTO projects (id, name, description, color, entity_id, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![project.id, project.name, project.description, project.color, project.entity_id, project.created_at, project.updated_at],
    )
    .map_err(|e| format!("Erreur création projet: {e}"))?;
    Ok(())
}

pub fn update_project(pool: &DbPool, project: &Project) -> Result<(), String> {
    let conn = pool.get().map_err(|e| format!("DB: {e}"))?;
    conn.execute(
        "UPDATE projects SET name = ?2, description = ?3, color = ?4, entity_id = ?5, updated_at = ?6 WHERE id = ?1",
        params![project.id, project.name, project.description, project.color, project.entity_id, project.updated_at],
    )
    .map_err(|e| format!("Erreur mise à jour projet: {e}"))?;
    Ok(())
}

pub fn list_projects_by_entity(pool: &DbPool, entity_id: &str) -> Result<Vec<Project>, String> {
    let conn = pool.get().map_err(|e| format!("DB: {e}"))?;
    let mut stmt = conn
        .prepare("SELECT id, name, description, color, entity_id, created_at, updated_at FROM projects WHERE entity_id = ?1 ORDER BY name")
        .map_err(|e| format!("DB: {e}"))?;
    let rows = stmt
        .query_map(params![entity_id], |row| {
            Ok(Project {
                id: row.get(0)?,
                name: row.get(1)?,
                description: row.get(2)?,
                color: row.get(3)?,
                entity_id: row.get(4)?,
                created_at: row.get(5)?,
                updated_at: row.get(6)?,
            })
        })
        .map_err(|e| format!("DB: {e}"))?;
    rows.map(|r| r.map_err(|e| format!("DB: {e}"))).collect()
}

pub fn delete_project(pool: &DbPool, id: &str) -> Result<(), String> {
    let conn = pool.get().map_err(|e| format!("DB: {e}"))?;
    conn.execute("DELETE FROM projects WHERE id = ?1", params![id])
        .map_err(|e| format!("Erreur suppression projet: {e}"))?;
    Ok(())
}

pub fn assign_project(pool: &DbPool, transcription_id: &str, project_id: Option<&str>) -> Result<(), String> {
    let conn = pool.get().map_err(|e| format!("DB: {e}"))?;
    conn.execute(
        "UPDATE transcription_index SET project_id = ?2 WHERE id = ?1",
        params![transcription_id, project_id],
    )
    .map_err(|e| format!("Erreur assignation projet: {e}"))?;
    Ok(())
}

pub fn list_transcriptions_by_project(pool: &DbPool, project_id: &str) -> Result<Vec<TranscriptionIndex>, String> {
    let conn = pool.get().map_err(|e| format!("DB: {e}"))?;
    let mut stmt = conn
        .prepare("SELECT id, project_id, date, duration_seconds, model, language, indexed_at FROM transcription_index WHERE project_id = ?1 ORDER BY date DESC")
        .map_err(|e| format!("DB: {e}"))?;
    let rows = stmt
        .query_map(params![project_id], |row| {
            Ok(TranscriptionIndex {
                id: row.get(0)?,
                project_id: row.get(1)?,
                date: row.get(2)?,
                duration_seconds: row.get(3)?,
                model: row.get(4)?,
                language: row.get(5)?,
                indexed_at: row.get(6)?,
            })
        })
        .map_err(|e| format!("DB: {e}"))?;
    rows.map(|r| r.map_err(|e| format!("DB: {e}"))).collect()
}

// ─── Speakers globaux ────────────────────────────────────────────────────────

pub fn list_speakers(pool: &DbPool) -> Result<Vec<Speaker>, String> {
    let conn = pool.get().map_err(|e| format!("DB: {e}"))?;
    let mut stmt = conn
        .prepare("SELECT id, name, avatar_color, entity_id, created_at, updated_at FROM speakers ORDER BY name")
        .map_err(|e| format!("DB: {e}"))?;
    let rows = stmt
        .query_map([], |row| {
            Ok(Speaker {
                id: row.get(0)?,
                name: row.get(1)?,
                avatar_color: row.get(2)?,
                entity_id: row.get(3)?,
                created_at: row.get(4)?,
                updated_at: row.get(5)?,
            })
        })
        .map_err(|e| format!("DB: {e}"))?;
    rows.map(|r| r.map_err(|e| format!("DB: {e}"))).collect()
}

pub fn get_speaker(pool: &DbPool, id: &str) -> Result<Speaker, String> {
    let conn = pool.get().map_err(|e| format!("DB: {e}"))?;
    conn.query_row(
        "SELECT id, name, avatar_color, entity_id, created_at, updated_at FROM speakers WHERE id = ?1",
        params![id],
        |row| {
            Ok(Speaker {
                id: row.get(0)?,
                name: row.get(1)?,
                avatar_color: row.get(2)?,
                entity_id: row.get(3)?,
                created_at: row.get(4)?,
                updated_at: row.get(5)?,
            })
        },
    )
    .map_err(|e| format!("Speaker {id} introuvable: {e}"))
}

pub fn search_speakers(pool: &DbPool, query: &str) -> Result<Vec<Speaker>, String> {
    let conn = pool.get().map_err(|e| format!("DB: {e}"))?;
    let pattern = format!("%{}%", query.to_lowercase());
    let mut stmt = conn
        .prepare("SELECT id, name, avatar_color, entity_id, created_at, updated_at FROM speakers WHERE LOWER(name) LIKE ?1 ORDER BY name LIMIT 8")
        .map_err(|e| format!("DB: {e}"))?;
    let rows = stmt
        .query_map(params![pattern], |row| {
            Ok(Speaker {
                id: row.get(0)?,
                name: row.get(1)?,
                avatar_color: row.get(2)?,
                entity_id: row.get(3)?,
                created_at: row.get(4)?,
                updated_at: row.get(5)?,
            })
        })
        .map_err(|e| format!("DB: {e}"))?;
    rows.map(|r| r.map_err(|e| format!("DB: {e}"))).collect()
}

pub fn create_speaker(pool: &DbPool, speaker: &Speaker) -> Result<(), String> {
    let conn = pool.get().map_err(|e| format!("DB: {e}"))?;
    conn.execute(
        "INSERT INTO speakers (id, name, avatar_color, entity_id, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![speaker.id, speaker.name, speaker.avatar_color, speaker.entity_id, speaker.created_at, speaker.updated_at],
    )
    .map_err(|e| format!("Erreur création speaker: {e}"))?;
    Ok(())
}

pub fn update_speaker(pool: &DbPool, speaker: &Speaker) -> Result<(), String> {
    let conn = pool.get().map_err(|e| format!("DB: {e}"))?;
    conn.execute(
        "UPDATE speakers SET name = ?2, avatar_color = ?3, entity_id = ?4, updated_at = ?5 WHERE id = ?1",
        params![speaker.id, speaker.name, speaker.avatar_color, speaker.entity_id, speaker.updated_at],
    )
    .map_err(|e| format!("Erreur mise à jour speaker: {e}"))?;
    Ok(())
}

pub fn list_speakers_by_entity(pool: &DbPool, entity_id: &str) -> Result<Vec<Speaker>, String> {
    let conn = pool.get().map_err(|e| format!("DB: {e}"))?;
    let mut stmt = conn
        .prepare("SELECT id, name, avatar_color, entity_id, created_at, updated_at FROM speakers WHERE entity_id = ?1 ORDER BY name")
        .map_err(|e| format!("DB: {e}"))?;
    let rows = stmt
        .query_map(params![entity_id], |row| {
            Ok(Speaker {
                id: row.get(0)?,
                name: row.get(1)?,
                avatar_color: row.get(2)?,
                entity_id: row.get(3)?,
                created_at: row.get(4)?,
                updated_at: row.get(5)?,
            })
        })
        .map_err(|e| format!("DB: {e}"))?;
    rows.map(|r| r.map_err(|e| format!("DB: {e}"))).collect()
}

pub fn delete_speaker(pool: &DbPool, id: &str) -> Result<(), String> {
    let conn = pool.get().map_err(|e| format!("DB: {e}"))?;
    conn.execute("DELETE FROM speakers WHERE id = ?1", params![id])
        .map_err(|e| format!("Erreur suppression speaker: {e}"))?;
    Ok(())
}

/// Fusionne source_id dans target_id :
/// - réassigne tous les liens transcription_speakers
/// - supprime le speaker source
pub fn merge_speakers(pool: &DbPool, target_id: &str, source_id: &str) -> Result<(), String> {
    let conn = pool.get().map_err(|e| format!("DB: {e}"))?;
    // Réassigner les liens (évite les doublons de clé primaire avec INSERT OR REPLACE)
    conn.execute(
        "UPDATE OR REPLACE transcription_speakers SET speaker_id = ?1 WHERE speaker_id = ?2",
        params![target_id, source_id],
    )
    .map_err(|e| format!("Erreur réassignation liens: {e}"))?;
    // Supprimer le speaker source
    conn.execute("DELETE FROM speakers WHERE id = ?1", params![source_id])
        .map_err(|e| format!("Erreur suppression speaker source: {e}"))?;
    Ok(())
}

pub fn list_transcriptions_by_speaker(pool: &DbPool, speaker_id: &str) -> Result<Vec<TranscriptionIndex>, String> {
    let conn = pool.get().map_err(|e| format!("DB: {e}"))?;
    let mut stmt = conn
        .prepare(
            "SELECT ti.id, ti.project_id, ti.date, ti.duration_seconds, ti.model, ti.language, ti.indexed_at
             FROM transcription_index ti
             JOIN transcription_speakers ts ON ts.transcription_id = ti.id
             WHERE ts.speaker_id = ?1
             ORDER BY ti.date DESC",
        )
        .map_err(|e| format!("DB: {e}"))?;
    let rows = stmt
        .query_map(params![speaker_id], |row| {
            Ok(TranscriptionIndex {
                id: row.get(0)?,
                project_id: row.get(1)?,
                date: row.get(2)?,
                duration_seconds: row.get(3)?,
                model: row.get(4)?,
                language: row.get(5)?,
                indexed_at: row.get(6)?,
            })
        })
        .map_err(|e| format!("DB: {e}"))?;
    rows.map(|r| r.map_err(|e| format!("DB: {e}"))).collect()
}

// ─── Transcription index ─────────────────────────────────────────────────────

pub fn list_transcription_index(pool: &DbPool) -> Result<Vec<TranscriptionIndex>, String> {
    let conn = pool.get().map_err(|e| format!("DB: {e}"))?;
    let mut stmt = conn
        .prepare("SELECT id, project_id, date, duration_seconds, model, language, indexed_at FROM transcription_index ORDER BY date DESC")
        .map_err(|e| format!("DB: {e}"))?;
    let rows = stmt
        .query_map([], |row| {
            Ok(TranscriptionIndex {
                id: row.get(0)?,
                project_id: row.get(1)?,
                date: row.get(2)?,
                duration_seconds: row.get(3)?,
                model: row.get(4)?,
                language: row.get(5)?,
                indexed_at: row.get(6)?,
            })
        })
        .map_err(|e| format!("DB: {e}"))?;
    rows.map(|r| r.map_err(|e| format!("DB: {e}"))).collect()
}

pub fn get_transcription_index(pool: &DbPool, id: &str) -> Result<TranscriptionIndex, String> {
    let conn = pool.get().map_err(|e| format!("DB: {e}"))?;
    conn.query_row(
        "SELECT id, project_id, date, duration_seconds, model, language, indexed_at FROM transcription_index WHERE id = ?1",
        params![id],
        |row| {
            Ok(TranscriptionIndex {
                id: row.get(0)?,
                project_id: row.get(1)?,
                date: row.get(2)?,
                duration_seconds: row.get(3)?,
                model: row.get(4)?,
                language: row.get(5)?,
                indexed_at: row.get(6)?,
            })
        },
    )
    .map_err(|e| format!("Index transcription {id} introuvable: {e}"))
}

pub fn upsert_transcription_index(pool: &DbPool, idx: &TranscriptionIndex) -> Result<(), String> {
    let conn = pool.get().map_err(|e| format!("DB: {e}"))?;
    conn.execute(
        "INSERT INTO transcription_index (id, project_id, date, duration_seconds, model, language, indexed_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
         ON CONFLICT(id) DO UPDATE SET
           date = excluded.date,
           duration_seconds = excluded.duration_seconds,
           model = excluded.model,
           language = excluded.language,
           indexed_at = excluded.indexed_at",
        params![idx.id, idx.project_id, idx.date, idx.duration_seconds, idx.model, idx.language, idx.indexed_at],
    )
    .map_err(|e| format!("Erreur upsert index: {e}"))?;
    Ok(())
}

pub fn delete_transcription_index(pool: &DbPool, id: &str) -> Result<(), String> {
    let conn = pool.get().map_err(|e| format!("DB: {e}"))?;
    conn.execute("DELETE FROM transcription_index WHERE id = ?1", params![id])
        .map_err(|e| format!("Erreur suppression index: {e}"))?;
    Ok(())
}

// ─── Transcription speakers (liens SPEAKER_XX → global) ─────────────────────

pub fn get_transcription_speakers(pool: &DbPool, transcription_id: &str) -> Result<Vec<TranscriptionSpeaker>, String> {
    let conn = pool.get().map_err(|e| format!("DB: {e}"))?;
    let mut stmt = conn
        .prepare(
            "SELECT ts.transcription_id, ts.label, ts.speaker_id, e.color
             FROM transcription_speakers ts
             LEFT JOIN speakers s ON ts.speaker_id = s.id
             LEFT JOIN entities e ON s.entity_id = e.id
             WHERE ts.transcription_id = ?1"
        )
        .map_err(|e| format!("DB: {e}"))?;
    let rows = stmt
        .query_map(params![transcription_id], |row| {
            Ok(TranscriptionSpeaker {
                transcription_id: row.get(0)?,
                label: row.get(1)?,
                speaker_id: row.get(2)?,
                entity_color: row.get(3)?,
            })
        })
        .map_err(|e| format!("DB: {e}"))?;
    rows.map(|r| r.map_err(|e| format!("DB: {e}"))).collect()
}

pub fn upsert_transcription_speaker(pool: &DbPool, ts: &TranscriptionSpeaker) -> Result<(), String> {
    let conn = pool.get().map_err(|e| format!("DB: {e}"))?;
    conn.execute(
        "INSERT INTO transcription_speakers (transcription_id, label, speaker_id) VALUES (?1, ?2, ?3)
         ON CONFLICT(transcription_id, label) DO UPDATE SET speaker_id = excluded.speaker_id",
        params![ts.transcription_id, ts.label, ts.speaker_id],
    )
    .map_err(|e| format!("Erreur upsert transcription_speaker: {e}"))?;
    Ok(())
}

/// Initialise les lignes transcription_speakers pour une transcription (sans speaker_id).
pub fn init_transcription_speakers(pool: &DbPool, transcription_id: &str, labels: &[String]) -> Result<(), String> {
    let conn = pool.get().map_err(|e| format!("DB: {e}"))?;
    for label in labels {
        conn.execute(
            "INSERT OR IGNORE INTO transcription_speakers (transcription_id, label, speaker_id) VALUES (?1, ?2, NULL)",
            params![transcription_id, label],
        )
        .map_err(|e| format!("Erreur init speaker {label}: {e}"))?;
    }
    Ok(())
}

// ─── Entities ────────────────────────────────────────────────────────────────

pub fn list_entities(pool: &DbPool) -> Result<Vec<Entity>, String> {
    let conn = pool.get().map_err(|e| format!("DB: {e}"))?;
    let mut stmt = conn
        .prepare("SELECT id, name, description, color, created_at, updated_at FROM entities ORDER BY name")
        .map_err(|e| format!("DB: {e}"))?;
    let rows = stmt
        .query_map([], |row| {
            Ok(Entity {
                id: row.get(0)?,
                name: row.get(1)?,
                description: row.get(2)?,
                color: row.get(3)?,
                created_at: row.get(4)?,
                updated_at: row.get(5)?,
            })
        })
        .map_err(|e| format!("DB: {e}"))?;
    rows.map(|r| r.map_err(|e| format!("DB: {e}"))).collect()
}

pub fn get_entity(pool: &DbPool, id: &str) -> Result<Entity, String> {
    let conn = pool.get().map_err(|e| format!("DB: {e}"))?;
    conn.query_row(
        "SELECT id, name, description, color, created_at, updated_at FROM entities WHERE id = ?1",
        params![id],
        |row| {
            Ok(Entity {
                id: row.get(0)?,
                name: row.get(1)?,
                description: row.get(2)?,
                color: row.get(3)?,
                created_at: row.get(4)?,
                updated_at: row.get(5)?,
            })
        },
    )
    .map_err(|e| format!("Entité {id} introuvable: {e}"))
}

pub fn create_entity(pool: &DbPool, entity: &Entity) -> Result<(), String> {
    let conn = pool.get().map_err(|e| format!("DB: {e}"))?;
    conn.execute(
        "INSERT INTO entities (id, name, description, color, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![entity.id, entity.name, entity.description, entity.color, entity.created_at, entity.updated_at],
    )
    .map_err(|e| format!("Erreur création entité: {e}"))?;
    Ok(())
}

pub fn update_entity(pool: &DbPool, entity: &Entity) -> Result<(), String> {
    let conn = pool.get().map_err(|e| format!("DB: {e}"))?;
    conn.execute(
        "UPDATE entities SET name = ?2, description = ?3, color = ?4, updated_at = ?5 WHERE id = ?1",
        params![entity.id, entity.name, entity.description, entity.color, entity.updated_at],
    )
    .map_err(|e| format!("Erreur mise à jour entité: {e}"))?;
    Ok(())
}

pub fn delete_entity(pool: &DbPool, id: &str) -> Result<(), String> {
    let conn = pool.get().map_err(|e| format!("DB: {e}"))?;
    conn.execute("DELETE FROM entities WHERE id = ?1", params![id])
        .map_err(|e| format!("Erreur suppression entité: {e}"))?;
    Ok(())
}

pub fn indexed_ids(pool: &DbPool) -> Result<Vec<String>, String> {
    let conn = pool.get().map_err(|e| format!("DB: {e}"))?;
    let mut stmt = conn
        .prepare("SELECT id FROM transcription_index")
        .map_err(|e| format!("DB: {e}"))?;
    let rows = stmt
        .query_map([], |row| row.get::<_, String>(0))
        .map_err(|e| format!("DB: {e}"))?;
    rows.map(|r| r.map_err(|e| format!("DB: {e}"))).collect()
}
