# Scribe

App native de transcription et diarisation de visios (Google Meet, etc.).
Enregistrement audio systeme via ScreenCaptureKit, transcription Whisper, diarisation pyannote, gestion structuree par projets/speakers/entites.

Fait partie de l'ecosysteme **Axiome**.

## Stack

| Couche | Technologies |
|--------|-------------|
| Desktop | Tauri 2 (Rust) — app native macOS, tray icon |
| Frontend | Vue 3 + TypeScript + Vite 7 + TailwindCSS 4 |
| Base de donnees | SQLite (rusqlite + r2d2) |
| Transcription | Python — `faster-whisper` + `pyannote.audio` (subprocess) |
| Audio | ScreenCaptureKit via `capture_helper` (Swift, macOS natif) |

## Prerequisites

- **Rust** (stable) — `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`
- **bun** — `curl -fsSL https://bun.sh/install | bash`
- **Python 3.10+** avec venv
- **ffmpeg** — `brew install ffmpeg`
- **Token Hugging Face** avec acces aux modeles pyannote

## Installation

```bash
# Dependencies frontend
bun install

# Venv Python (transcription ML)
python3 -m venv src-tauri/python/.venv
source src-tauri/python/.venv/bin/activate
pip install faster-whisper pyannote.audio torch python-dotenv
```

## Configuration Hugging Face

La diarisation pyannote necessite un token Hugging Face et l'acceptation des conditions d'utilisation de plusieurs modeles.

### 1. Creer un token

- Aller sur https://huggingface.co/settings/tokens
- Creer un token avec les droits **Read**

### 2. Accepter les modeles pyannote

Visiter chaque page et cliquer "Agree and access repository" :

- https://huggingface.co/pyannote/speaker-diarization-3.1
- https://huggingface.co/pyannote/speaker-diarization-community-1
- https://huggingface.co/pyannote/segmentation-3.0

### 3. Configurer le token

Deux options :
- **Via l'app** : Parametres → champ "HF Token"
- **Via `.env`** a la racine du projet : `HF_TOKEN=hf_xxx`

> Au premier lancement, les modeles Whisper (~1-3GB selon le modele) et pyannote (~300MB) seront telecharges automatiquement dans `~/.cache/huggingface/`.

## Lancement

```bash
# Dev (Tauri + Vite HMR)
bun tauri dev

# Build production
bun tauri build
```

## Structure

```
scribe/
├── src/                    # Frontend Vue 3
│   ├── main.ts             # Point d'entree
│   ├── App.vue             # Composant racine
│   ├── index.css           # TailwindCSS + tokens Axiome
│   ├── components/         # Atomic design (atoms/molecules/organisms)
│   ├── types/              # Types TypeScript
│   └── utils/parsers/      # Parsers d'import (Tactiq, Read.ai)
├── src-tauri/              # Backend Rust/Tauri
│   ├── src/
│   │   ├── lib.rs          # Setup Tauri + plugins
│   │   ├── tray.rs         # Menu bar / tray icon
│   │   ├── commands/       # IPC commands (projets, speakers, transcription...)
│   │   └── domain/         # Logique metier (db, models, recorder, transcriber)
│   ├── python/             # Scripts ML (transcribe.py, transcribe_cli.py)
│   ├── capture_helper      # Binary Swift — capture audio ScreenCaptureKit
│   └── tauri.conf.json     # Config Tauri
├── .env                    # HF_TOKEN
├── ROADMAP.md              # Fonctionnalites V1/V2
└── REQUIREMENTS.md         # Prerequisites detailles par OS
```

## Modeles Whisper

| Modele    | Precision | RAM   | Vitesse |
|-----------|-----------|-------|---------|
| large-v3  | best      | ~5GB  | Lent    |
| medium    | bon       | ~2GB  | Moyen   |
| small     | correct   | ~1GB  | Rapide  |

Sur Mac M1 16GB, `large-v3` tourne confortablement.

## Notes

- Tout tourne en local, aucune donnee envoyee
- Premier lancement : telechargement des modeles Whisper + pyannote (~2-3GB)
- Audio capture via ScreenCaptureKit (macOS natif, zero config utilisateur)
