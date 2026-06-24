# ROADMAP — Scribe

## V1 — Terminee

- [x] Transcription fichier (faster-whisper)
- [x] Diarisation automatique (pyannote)
- [x] Export TXT + Markdown structure par intervenant
- [x] Enregistrement audio systeme via ScreenCaptureKit (sans BlackHole, zero config)
- [x] Interface menu bar : Demarrer / Stop + Transcrire
- [x] Renommage manuel des speakers post-transcription (SPEAKER_00 → Prenom)

---

## V2 — Interface de gestion (en cours)

### Gestion des speakers

- [x] Liste globale des speakers (creation, edition, suppression)
- [x] Vue detail speaker avec historique
- [x] Fusion de speakers (merge avec historique)
- [x] Lien speaker ↔ entite
- [x] Auto-generation couleur avatar
- [x] Speaker "Moi" configurable dans les parametres
- [ ] Enregistrement vocal de reference (~30s) pour profil
- [ ] Matching automatique voix → profil connu
- [ ] Persistance des associations recurrentes

### Gestion des projets

- [x] CRUD projets (creation, edition, suppression, couleur)
- [x] Vue detail projet avec transcriptions liees
- [ ] Tags pour organiser les visios

### Gestion des entites

- [x] CRUD entites (clients, equipes...)
- [x] Vue detail entite avec projets et speakers lies
- [x] Relations bidirectionnelles entites ↔ speakers ↔ projets

### Import de transcriptions externes

- [x] Import single file avec review et speaker mapping
- [x] Import batch multi-fichiers
- [x] Parser Tactiq (.md)
- [x] Parser Read.ai (.md)
- [x] Auto-detection du format
- [x] Creation automatique de speakers a l'import

### Parametres

- [x] Configuration HF Token
- [x] Modele Whisper par defaut
- [x] Langue par defaut
- [x] Configuration speaker "Moi"

---

## V2 — Reste a faire

### Lecteur audio synchronise
- [ ] Lecteur audio integre dans la vue transcription
- [ ] Clic sur un segment → seek audio a la position
- [ ] Surlignage du segment en cours de lecture

### Recherche
- [ ] Recherche full-text dans toutes les transcriptions
- [ ] Filtres par projet, speaker, date

### Export
- [ ] Export PDF mise en page conversation
- [ ] Amelioration de l'export Markdown

### Resume automatique
- [ ] Resume via LLM local (ollama) ou API Claude
- [ ] Points cles / actions items extraits automatiquement

---

## V3 — Ameliorations techniques

### Transcription
- [ ] Support multi-langue par segment (reunions mixtes FR/EN)
- [ ] Detection automatique du nombre de speakers
- [ ] Amelioration de la fusion diarisation/transcription sur les chevauchements

### Multi-plateforme (audio)
- [ ] **Windows** : WASAPI loopback via `cpal` (remplace ScreenCaptureKit)
- [ ] **Linux** : PulseAudio/PipeWire monitor source via `cpal`
- [ ] Compilation conditionnelle : `recorder.rs` macOS (Swift) vs Windows/Linux (cpal)
- [ ] Capture micro + son systeme en parallele sur macOS
