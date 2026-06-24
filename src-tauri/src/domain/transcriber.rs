/// Lance transcribe_cli.py en subprocess et parse sa sortie JSON.
/// La progression (stderr) est émise via Tauri event "transcription:progress".
use std::collections::HashMap;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Command, Stdio};

use chrono::Utc;
use serde::Deserialize;
use tauri::{AppHandle, Emitter};
use uuid::Uuid;

use crate::domain::db::DbPool;
use crate::domain::storage::{self, Segment, TranscriptionRecord};

/// Payload de l'event "transcription:progress"
#[derive(Clone, serde::Serialize)]
pub struct ProgressEvent {
    pub id: String,
    pub message: String,
}

/// Sortie JSON de transcribe_cli.py
#[derive(Debug, Deserialize)]
struct CliOutput {
    segments: Vec<CliSegment>,
    txt: String,
    markdown: String,
    language: String,
    duration: f64,
}

#[derive(Debug, Deserialize)]
struct CliSegment {
    speaker: String,
    start: f64,
    end: f64,
    text: String,
}

pub struct TranscribeOptions {
    pub audio_path: String,
    pub model: String,
    pub language: String,
    pub num_speakers: Option<u32>,
    pub hf_token: String,
    /// Répertoire racine du projet (pour importer transcribe.py)
    pub project_root: PathBuf,
    /// Python executable à utiliser (depuis le venv)
    pub python_path: PathBuf,
    /// Dossier de destination des transcriptions JSON
    pub transcriptions_dir: PathBuf,
}

pub fn run(app: &AppHandle, opts: TranscribeOptions, pool: &DbPool) -> Result<TranscriptionRecord, String> {
    let id = Uuid::new_v4().to_string();
    let id_clone = id.clone();

    let mut args = vec![
        opts.project_root
            .join("transcribe_cli.py")
            .to_string_lossy()
            .to_string(),
        "--input".to_string(),
        opts.audio_path.clone(),
        "--model".to_string(),
        opts.model.clone(),
        "--language".to_string(),
        opts.language.clone(),
    ];
    if let Some(n) = opts.num_speakers {
        args.push("--num-speakers".to_string());
        args.push(n.to_string());
    }

    let mut child = Command::new(&opts.python_path)
        .args(&args)
        .current_dir(&opts.project_root)
        .env("HF_TOKEN", &opts.hf_token)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Impossible de lancer Python: {e}"))?;

    // Lecture stderr en temps réel → events de progression
    let stderr = child.stderr.take().unwrap();
    let app_clone = app.clone();
    let id_for_thread = id_clone.clone();
    std::thread::spawn(move || {
        let reader = BufReader::new(stderr);
        for line in reader.lines().flatten() {
            let _ = app_clone.emit(
                "transcription:progress",
                ProgressEvent {
                    id: id_for_thread.clone(),
                    message: line,
                },
            );
        }
    });

    // Lecture stdout complète → JSON
    let output = child.wait_with_output().map_err(|e| format!("Erreur attente subprocess: {e}"))?;

    if !output.status.success() {
        return Err(format!(
            "transcribe_cli.py a échoué (code {})",
            output.status.code().unwrap_or(-1)
        ));
    }

    let json_str =
        String::from_utf8(output.stdout).map_err(|e| format!("Sortie non-UTF8: {e}"))?;

    let cli_output: CliOutput =
        serde_json::from_str(&json_str).map_err(|e| format!("JSON invalide: {e}\n{json_str}"))?;

    // Collecte les speakers uniques
    let speakers: HashMap<String, Option<String>> = cli_output
        .segments
        .iter()
        .map(|s| (s.speaker.clone(), None))
        .collect();

    let record = TranscriptionRecord {
        id: id.clone(),
        date: Utc::now(),
        duration_seconds: cli_output.duration,
        audio_file: opts.audio_path,
        model: opts.model,
        language: cli_output.language,
        speakers,
        segments: cli_output
            .segments
            .into_iter()
            .map(|s| Segment {
                speaker: s.speaker,
                start: s.start,
                end: s.end,
                text: s.text,
            })
            .collect(),
        txt: cli_output.txt,
        markdown: cli_output.markdown,
    };

    storage::save(&record, &opts.transcriptions_dir, pool)?;
    Ok(record)
}
