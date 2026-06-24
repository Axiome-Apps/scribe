/// State global de l'application, partagé entre les commandes Tauri et le tray.
use crate::domain::recorder::Recorder;

#[derive(Debug, PartialEq, Clone)]
pub enum RecorderStatus {
    Idle,
    Recording,
    Transcribing,
}

pub struct AppStateInner {
    pub recorder: Recorder,
    pub status: RecorderStatus,
    pub current_id: Option<String>,
    /// Chemin du WAV enregistré, en attente de transcription
    pub pending_audio: Option<String>,
}

impl AppStateInner {
    pub fn new() -> Self {
        AppStateInner {
            recorder: Recorder::new(),
            status: RecorderStatus::Idle,
            current_id: None,
            pending_audio: None,
        }
    }
}
