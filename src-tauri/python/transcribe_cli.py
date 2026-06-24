#!/usr/bin/env python3
"""
Thin CLI wrapper autour de transcribe_and_diarize.
Utilisé par Tauri comme subprocess Python pour le ML.

Usage:
    HF_TOKEN=<token> python transcribe_cli.py --input audio.wav [options]

Output:
    JSON vers stdout (segments, txt, markdown, duration, language)
    Logs de progression vers stderr
"""
import argparse
import json
import os
import sys

from transcribe import transcribe_and_diarize


def main() -> None:
    parser = argparse.ArgumentParser(description="Transcription + diarisation CLI")
    parser.add_argument("--input", required=True, help="Chemin vers le fichier audio/vidéo")
    parser.add_argument("--model", default="large-v3", help="Modèle Whisper (défaut: large-v3)")
    parser.add_argument("--language", default="fr", help="Langue de transcription (défaut: fr)")
    parser.add_argument(
        "--num-speakers", type=int, default=None,
        help="Nombre de speakers attendus (optionnel)"
    )
    args = parser.parse_args()

    hf_token = os.environ.get("HF_TOKEN")
    if not hf_token:
        print("Erreur: HF_TOKEN non défini dans l'environnement", file=sys.stderr)
        sys.exit(1)

    if not os.path.exists(args.input):
        print(f"Erreur: fichier introuvable: {args.input}", file=sys.stderr)
        sys.exit(1)

    def progress(msg: str) -> None:
        print(msg, file=sys.stderr, flush=True)

    try:
        result = transcribe_and_diarize(
            input_path=args.input,
            hf_token=hf_token,
            whisper_model=args.model,
            language=args.language,
            num_speakers=args.num_speakers,
            progress_callback=progress,
        )
        print(json.dumps(result, ensure_ascii=False))
    except Exception as e:
        print(f"Erreur: {e}", file=sys.stderr)
        sys.exit(1)


if __name__ == "__main__":
    main()
