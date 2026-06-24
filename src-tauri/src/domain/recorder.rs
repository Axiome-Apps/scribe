/// Capture audio système via capture_helper (ScreenCaptureKit sur macOS).
/// Le helper est lancé en subprocess ; "stop\n" sur stdin déclenche l'arrêt.
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, Command, Stdio};
use tauri::{AppHandle, Emitter};

fn helper_path() -> Result<PathBuf, String> {
    // En dev : binaire compilé à côté de src-tauri/
    let dev = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("capture_helper");
    if dev.exists() {
        return Ok(dev);
    }
    // En prod : bundlé dans les resources Tauri
    Err("capture_helper introuvable (dev: src-tauri/capture_helper, lancer bun tauri dev pour compiler)".into())
}

pub struct AudioSources {
    pub system: bool,
    pub mic: bool,
}

/// Démarre capture_helper, attend "ready", puis lance un thread pour émettre les niveaux.
/// Retourne (child, stdin).
fn spawn_capture(output: &str, sources: &AudioSources, app: AppHandle) -> Result<(Child, ChildStdin), String> {
    let helper = helper_path()?;

    let mut cmd = Command::new(&helper);
    cmd.arg(output);
    if !sources.system { cmd.arg("--no-system"); }
    if !sources.mic    { cmd.arg("--no-mic"); }

    let mut child = cmd
        .stdin(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Impossible de lancer capture_helper: {e}"))?;

    // Attend "ready\n" sur stderr avant de rendre la main
    let stderr = child.stderr.take().unwrap();
    let mut reader = BufReader::new(stderr);
    let mut line = String::new();
    loop {
        line.clear();
        reader
            .read_line(&mut line)
            .map_err(|e| format!("Erreur lecture stderr helper: {e}"))?;
        let trimmed = line.trim();
        if trimmed == "ready" {
            break;
        }
        if trimmed.starts_with("Erreur") || line.is_empty() {
            return Err(format!("capture_helper a échoué: {trimmed}"));
        }
        eprintln!("[capture_helper] {trimmed}");
    }

    // Thread dédié : lit les niveaux audio (level:0.xx) et les émet en events Tauri
    let stderr_remaining = reader.into_inner();
    std::thread::spawn(move || {
        let mut reader = BufReader::new(stderr_remaining);
        let mut line = String::new();
        loop {
            line.clear();
            match reader.read_line(&mut line) {
                Ok(0) => break,
                Ok(_) => {
                    let trimmed = line.trim();
                    if let Some(val) = trimmed.strip_prefix("level:") {
                        if let Ok(level) = val.parse::<f32>() {
                            let _ = app.emit("recording:level", level);
                        }
                    } else if !trimmed.is_empty() {
                        eprintln!("[capture_helper] {trimmed}");
                    }
                }
                Err(_) => break,
            }
        }
    });

    let stdin = child.stdin.take().unwrap();
    Ok((child, stdin))
}

fn kill_capture(child: &mut Option<Child>, stdin: &mut Option<ChildStdin>) {
    if let Some(mut s) = stdin.take() {
        let _ = writeln!(s, "stop");
    }
    if let Some(mut c) = child.take() {
        let _ = c.wait();
    }
}

pub struct Recorder {
    child: Option<Child>,
    stdin: Option<ChildStdin>,
    tmp_wav: Option<PathBuf>,
    monitor_child: Option<Child>,
    monitor_stdin: Option<ChildStdin>,
}

impl Recorder {
    pub fn new() -> Self {
        Recorder {
            child: None,
            stdin: None,
            tmp_wav: None,
            monitor_child: None,
            monitor_stdin: None,
        }
    }

    pub fn start(&mut self, sources: AudioSources, app: AppHandle) -> Result<(), String> {
        if self.child.is_some() {
            return Err("Enregistrement déjà en cours".into());
        }
        self.stop_monitor();

        let tmp_wav = std::env::temp_dir().join(format!(
            "scribe_cap_{}.wav",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis()
        ));

        let (child, stdin) = spawn_capture(tmp_wav.to_string_lossy().as_ref(), &sources, app)?;
        self.child = Some(child);
        self.stdin = Some(stdin);
        self.tmp_wav = Some(tmp_wav);
        Ok(())
    }

    /// Mode moniteur : capture sans sauvegarder (diagnostic niveau audio).
    pub fn start_monitor(&mut self, sources: AudioSources, app: AppHandle) -> Result<(), String> {
        if self.monitor_child.is_some() {
            return Ok(());
        }
        let (child, stdin) = spawn_capture("/dev/null", &sources, app)?;
        self.monitor_child = Some(child);
        self.monitor_stdin = Some(stdin);
        Ok(())
    }

    pub fn stop_monitor(&mut self) {
        kill_capture(&mut self.monitor_child, &mut self.monitor_stdin);
    }

    /// Envoie "stop", attend la fin, déplace le WAV vers `output_path`.
    pub fn stop(&mut self, output_path: &str) -> Result<f64, String> {
        kill_capture(&mut self.child, &mut self.stdin);

        let tmp = self
            .tmp_wav
            .take()
            .ok_or("Chemin temporaire introuvable")?;

        if !tmp.exists() {
            return Err("Le fichier WAV n'a pas été créé par capture_helper".into());
        }

        std::fs::rename(&tmp, output_path)
            .map_err(|e| format!("Impossible de déplacer le WAV: {e}"))?;

        // Durée depuis la taille du fichier (float32, 16kHz, mono, header 44 octets)
        let size = std::fs::metadata(output_path)
            .map(|m| m.len())
            .unwrap_or(0);
        let duration = size.saturating_sub(44) as f64 / (16_000.0 * 4.0);
        Ok(duration)
    }
}
