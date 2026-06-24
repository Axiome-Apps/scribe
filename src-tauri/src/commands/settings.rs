/// Commandes Tauri pour la gestion des settings persistants.
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct Settings {
    pub hf_token: String,
    pub default_model: String,
    pub default_language: String,
    /// ID du speaker global représentant l'utilisateur courant (affiché "Moi" dans l'UI).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub self_speaker_id: Option<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            hf_token: String::new(),
            default_model: "large-v3".into(),
            default_language: "fr".into(),
            self_speaker_id: None,
        }
    }
}

fn settings_path() -> PathBuf {
    let home = dirs_next::home_dir().unwrap_or_default();
    home.join(".scribe").join("settings.json")
}

pub fn load_settings() -> Settings {
    let path = settings_path();
    std::fs::read_to_string(&path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

/// Retourne le dossier de transcriptions (toujours ~/.scribe/transcriptions).
pub fn transcriptions_dir() -> PathBuf {
    dirs_next::home_dir()
        .unwrap_or_default()
        .join(".scribe")
        .join("transcriptions")
}

/// Retourne le chemin de la base de données SQLite.
pub fn db_path() -> PathBuf {
    dirs_next::home_dir()
        .unwrap_or_default()
        .join(".scribe")
        .join("scribe.db")
}

#[tauri::command]
pub fn get_settings() -> Settings {
    load_settings()
}

#[tauri::command]
pub fn save_settings(settings: Settings) -> Result<(), String> {
    let path = settings_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Impossible de créer le répertoire settings: {e}"))?;
    }
    let content = serde_json::to_string_pretty(&settings)
        .map_err(|e| format!("Erreur sérialisation settings: {e}"))?;
    std::fs::write(&path, content).map_err(|e| format!("Erreur écriture settings: {e}"))
}
