# CLAUDE.md

## Projet

**Scribe** — App native de transcription et diarisation de visios (Google Meet et autres).
Enregistrement audio systeme via ScreenCaptureKit → transcription Whisper → diarisation pyannote → gestion structuree.

Scribe fait partie de l'ecosysteme **Axiome** — se referer a `../DESIGN.md` pour les choix visuels (couleurs, tokens, conventions CSS).

## Stack

### Desktop
- **Tauri 2** (Rust) — app native macOS, tray icon, IPC
- **SQLite** (rusqlite + r2d2) — persistence locale
- **Plugins Tauri** : shell, fs, dialog

### Frontend
- **Vue 3** + Composition API + TypeScript
- **Vite 7** — build + HMR (port 1420)
- **TailwindCSS 4** — styling avec tokens Axiome (`@theme` OKLCH)
- **Atomic design** : atoms / molecules / organisms

### Transcription (Python subprocess)
- **faster-whisper** — transcription audio → texte
- **pyannote.audio** — diarisation (identification des speakers)
- **torch** — backend ML (MPS sur Apple Silicon, sinon CPU)
- **ffmpeg** — extraction audio depuis video

### Audio systeme (macOS)
- **ScreenCaptureKit** via `capture_helper` (binary Swift compile)
- Zero config utilisateur (pas de BlackHole/Aggregate Device)

## Environnement

- Machine : Mac Mini M1 16GB
- OS : macOS
- Dossier projet : `/Users/vincentcottalorda/dev/perso/axiome/scribe`
- Package manager : **bun**
- Venv Python : `src-tauri/python/.venv` (local aux scripts ML)

## Conventions

- Langue du code : anglais
- Langue des commentaires : francais
- Modele Whisper par defaut : `large-v3`
- Langue de transcription par defaut : `fr`
- Speakers : labels pyannote (`SPEAKER_00`, `SPEAKER_01`...), renommage manuel post-transcription
- Path alias : `@/` → `./src/` (tsconfig + vite)

## Architecture

```
scribe/
├── src/                          # Frontend Vue 3
│   ├── main.ts                   # Point d'entree Vue
│   ├── App.vue                   # Composant racine + navigation
│   ├── index.css                 # TailwindCSS + tokens Axiome OKLCH
│   ├── components/
│   │   ├── atoms/                # Badge, Button, Spinner, StatusBadge, Toggle, VuMeter
│   │   ├── molecules/            # EntityPicker, SpeakerAutocomplete, TranscribeForm...
│   │   └── organisms/            # ControlPanel, ProjectsView, SpeakersView, TranscriptionView...
│   ├── types/                    # Types TS : color, entity, navigation, project, speaker, transcription
│   └── utils/parsers/            # Parsers d'import : Tactiq (.md), Read.ai (.md)
├── src-tauri/                    # Backend Rust
│   ├── tauri.conf.json           # Config Tauri (id: com.axiome.scribe)
│   ├── Cargo.toml                # Dependencies Rust
│   ├── src/
│   │   ├── main.rs               # Entrypoint binaire
│   │   ├── lib.rs                # Setup Tauri + plugins + state
│   │   ├── tray.rs               # Menu bar / tray icon
│   │   ├── commands/             # IPC commands Tauri
│   │   │   ├── entities.rs       # CRUD entites
│   │   │   ├── projects.rs       # CRUD projets
│   │   │   ├── speakers.rs       # Speakers par transcription
│   │   │   ├── global_speakers.rs # Speakers globaux
│   │   │   ├── transcription.rs  # Transcription + liste + detail
│   │   │   ├── recording.rs      # Start/stop enregistrement
│   │   │   └── settings.rs       # Parametres app
│   │   └── domain/               # Logique metier
│   │       ├── db.rs             # Pool SQLite + migrations
│   │       ├── models.rs         # Structs Serde
│   │       ├── recorder.rs       # Capture audio via capture_helper
│   │       ├── transcriber.rs    # Lance Python subprocess
│   │       ├── storage.rs        # Persistence transcriptions
│   │       └── state.rs          # AppState global
│   ├── python/                   # Scripts ML (bundles avec l'app)
│   │   ├── transcribe.py         # Pipeline : extraction + whisper + pyannote + fusion
│   │   └── transcribe_cli.py     # CLI wrapper → JSON stdout + progress stderr
│   └── capture_helper            # Binary Swift — ScreenCaptureKit
├── .env                          # HF_TOKEN pour Hugging Face
├── package.json                  # bun dependencies (vue, tauri, tailwind)
├── tsconfig.json                 # TS config + path alias @/
├── vite.config.ts                # Vite + Vue + TailwindCSS + alias
├── README.md                     # Documentation projet
├── ROADMAP.md                    # Fonctionnalites V1/V2
└── REQUIREMENTS.md               # Prerequisites par OS
```

## Communication IPC

Le frontend communique avec le backend Rust via `invoke()` (Tauri IPC).
Les events temps reel (progression transcription, changement de status) passent par `listen()`.

Modules commands disponibles :
- `entities` : CRUD entites (clients, equipes...)
- `projects` : CRUD projets
- `speakers` / `global_speakers` : gestion speakers
- `transcription` : lancer, lister, consulter, supprimer
- `recording` : start/stop capture audio
- `settings` : parametres app (HF token, modele, langue, python path)
