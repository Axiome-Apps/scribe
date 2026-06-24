# Requirements — Scribe

## macOS (plateforme de developpement)

### Materiel recommande
- **CPU** : Apple Silicon M1+ (recommande) / Intel Core i5 8e gen+
- **RAM** : 8 GB minimum — 16 GB recommande pour large-v3
- **Stockage** : 10 GB libres (modeles ML + cache)

### Materiel teste
- Mac Mini M1 16 GB — large-v3 + pyannote : confortable

### Logiciels requis

| Outil | Installation | Notes |
|-------|-------------|-------|
| Rust (stable) | `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \| sh` | Backend Tauri |
| bun | `curl -fsSL https://bun.sh/install \| bash` | Package manager frontend |
| Python 3.10+ | Pre-installe ou `brew install python` | Scripts ML (venv local) |
| ffmpeg | `brew install ffmpeg` | Extraction audio |
| Xcode CLT | `xcode-select --install` | Compilation Rust/Swift |

### Audio
- **ScreenCaptureKit** (macOS 12.3+) via `capture_helper` Swift compile
- Zero configuration : pas besoin de BlackHole ni d'Aggregate Device
- PyTorch utilise **MPS** (Metal Performance Shaders) sur Apple Silicon

---

## Linux (compatible, non teste)

### Materiel recommande
- **CPU** : x86_64, 4 coeurs+
- **RAM** : 8 GB minimum — 16 GB recommande
- **GPU** : NVIDIA CUDA 11.8+ fortement recommande
- **Stockage** : 10 GB libres

### Logiciels requis
- Rust, bun, Python 3.10+, ffmpeg
- Librairies systeme pour Tauri : `webkit2gtk`, `libappindicator`, `librsvg`
- **Audio** : PulseAudio/PipeWire loopback (remplace ScreenCaptureKit)
  - `pactl load-module module-loopback` ou `pw-loopback`

### Notes
- `capture_helper` n'est pas disponible — necessite un recorder alternatif via `cpal`
- Avec GPU NVIDIA : Whisper et pyannote utilisent CUDA automatiquement

---

## Windows (compatible, non teste)

### Materiel recommande
- **CPU** : x86_64, Intel/AMD recent, 4 coeurs+
- **RAM** : 8 GB minimum — 16 GB recommande
- **GPU** : NVIDIA CUDA 11.8+ fortement recommande
- **Stockage** : 10 GB libres

### Logiciels requis
- Rust, bun, Python 3.10+ (via python.org, pas Microsoft Store)
- ffmpeg — ajouter au PATH
- Visual C++ Redistributable
- WebView2 Runtime (pre-installe sur Windows 10/11 recent)
- **Audio** : WASAPI loopback (remplace ScreenCaptureKit)

---

## Dependencies Python (toutes plateformes)

Installees dans le venv local `.venv` :

```
faster-whisper
pyannote.audio
torch
python-dotenv
```

## Dependencies Frontend (bun)

Gerees par `bun install` :

| Package | Role |
|---------|------|
| vue 3 | Framework UI |
| @tauri-apps/api | IPC avec le backend Rust |
| @tauri-apps/plugin-dialog | Dialogues natifs (file picker) |
| tailwindcss 4 | Styling |
| vite 7 | Build + HMR |
| typescript | Typage |

## Dependencies Rust (Cargo)

Gerees par Cargo dans `src-tauri/Cargo.toml` :

| Crate | Role |
|-------|------|
| tauri 2 | Framework desktop |
| rusqlite | SQLite |
| r2d2 + r2d2_sqlite | Connection pool |
| serde + serde_json | Serialisation |
| chrono | Dates |
| uuid | Identifiants uniques |
| tokio | Async runtime |
| dirs-next | Dossiers systeme |

---

## Modeles Whisper

| Modele    | RAM requise | Temps / 1h de visio* | Precision |
|-----------|-------------|----------------------|-----------|
| large-v3  | ~5 GB       | 5-12 min             | best      |
| medium    | ~2 GB       | 3-6 min              | bon       |
| small     | ~1 GB       | 1-3 min              | correct   |

*Estimations sur Apple Silicon. La diarisation pyannote ajoute ~2-4 min.

## Resume compatibilite

| Feature                  | macOS             | Linux          | Windows        |
|--------------------------|-------------------|----------------|----------------|
| App Tauri                | ScreenCaptureKit  | webkit2gtk     | WebView2       |
| Transcription Whisper    | MPS (M1/M2)      | CUDA (NVIDIA)  | CUDA (NVIDIA)  |
| Diarisation pyannote     | MPS               | CUDA           | CUDA           |
| Capture audio            | ScreenCaptureKit  | PulseAudio     | WASAPI         |
| Tray icon                | natif             | libappindicator| natif          |
