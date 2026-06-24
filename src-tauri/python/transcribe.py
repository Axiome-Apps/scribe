import os
import sys
import json
import subprocess
import tempfile
from pathlib import Path
from datetime import timedelta

from faster_whisper import WhisperModel
from pyannote.audio import Pipeline
import torch


def format_timestamp(seconds: float) -> str:
    td = timedelta(seconds=seconds)
    total_seconds = int(td.total_seconds())
    hours = total_seconds // 3600
    minutes = (total_seconds % 3600) // 60
    secs = total_seconds % 60
    ms = int((seconds - int(seconds)) * 1000)
    return f"{hours:02d}:{minutes:02d}:{secs:02d}.{ms:03d}"


def extract_audio(input_path: str, output_path: str) -> None:
    """Extract mono 16kHz WAV from any video/audio file using ffmpeg."""
    cmd = [
        "ffmpeg", "-y", "-i", input_path,
        "-ac", "1",           # mono
        "-ar", "16000",       # 16kHz (requis par pyannote)
        "-vn",                # pas de vidéo
        output_path
    ]
    result = subprocess.run(cmd, capture_output=True, text=True)
    if result.returncode != 0:
        raise RuntimeError(f"ffmpeg error: {result.stderr}")


def transcribe_and_diarize(
    input_path: str,
    hf_token: str,
    whisper_model: str = "large-v3",
    language: str = "fr",
    num_speakers: int = None,
    progress_callback=None
) -> dict:
    """
    Transcrit et diarise un fichier audio/vidéo.
    
    Returns:
        dict avec keys: segments, txt, markdown
    """

    def log(msg):
        if progress_callback:
            progress_callback(msg)
        else:
            print(msg, file=sys.stderr, flush=True)

    log("📁 Extraction de l'audio...")
    with tempfile.NamedTemporaryFile(suffix=".wav", delete=False) as tmp:
        wav_path = tmp.name

    try:
        extract_audio(input_path, wav_path)

        # --- Diarisation ---
        log("🔊 Chargement du modèle de diarisation...")
        diarization_pipeline = Pipeline.from_pretrained(
            "pyannote/speaker-diarization-3.1",
            token=hf_token
        )

        # Utilise MPS sur Mac M1 si dispo, sinon CPU
        device = "mps" if torch.backends.mps.is_available() else "cpu"
        diarization_pipeline.to(torch.device(device))

        log(f"🎙️ Diarisation en cours (device: {device})...")
        diarize_kwargs = {}
        if num_speakers:
            diarize_kwargs["num_speakers"] = num_speakers

        diarization = diarization_pipeline(wav_path, **diarize_kwargs)

        # Extraire les segments de diarisation
        # community-1 retourne DiarizeOutput (.speaker_diarization) ; 3.1 retourne une Annotation (.itertracks)
        speaker_segments = []
        if hasattr(diarization, 'speaker_diarization'):
            for turn, speaker in diarization.speaker_diarization:
                speaker_segments.append({"start": turn.start, "end": turn.end, "speaker": speaker})
        else:
            for turn, _, speaker in diarization.itertracks(yield_label=True):
                speaker_segments.append({"start": turn.start, "end": turn.end, "speaker": speaker})

        # --- Transcription Whisper ---
        log("✍️ Chargement de Whisper...")
        model = WhisperModel(whisper_model, device="cpu", compute_type="int8")

        log("✍️ Transcription en cours...")
        segments_iter, info = model.transcribe(
            wav_path,
            language=language,
            beam_size=5,
            word_timestamps=True
        )
        whisper_segments = list(segments_iter)

        log(f"✅ Langue détectée : {info.language} (confiance: {info.language_probability:.0%})")

        # --- Fusion diarisation + transcription ---
        log("🔗 Fusion des segments...")
        result_segments = merge_segments(whisper_segments, speaker_segments)

        # --- Génération des outputs ---
        txt_output = generate_txt(result_segments)
        md_output = generate_markdown(result_segments, Path(input_path).stem)

        return {
            "segments": result_segments,
            "txt": txt_output,
            "markdown": md_output,
            "language": info.language,
            "duration": info.duration
        }

    finally:
        os.unlink(wav_path)


def get_speaker_for_interval(start: float, end: float, speaker_segments: list) -> str:
    """Trouve le speaker avec le plus grand overlap sur l'intervalle [start, end]."""
    best = None
    best_overlap = 0.0
    for seg in speaker_segments:
        overlap = min(end, seg["end"]) - max(start, seg["start"])
        if overlap > best_overlap:
            best_overlap = overlap
            best = seg["speaker"]
    if best:
        return best
    # Fallback : segment de diarisation le plus proche
    if not speaker_segments:
        return "SPEAKER_?"
    closest = min(speaker_segments, key=lambda s: min(abs(start - s["end"]), abs(end - s["start"])))
    return closest["speaker"]


def merge_segments(whisper_segments, speaker_segments) -> list:
    """Fusionne les segments Whisper avec les labels de speaker."""
    result = []
    current_speaker = None
    current_text = []
    current_start = None
    current_end = None

    for seg in whisper_segments:
        speaker = get_speaker_for_interval(seg.start, seg.end, speaker_segments)

        if speaker != current_speaker and current_text:
            result.append({
                "speaker": current_speaker,
                "start": current_start,
                "end": current_end,
                "text": " ".join(current_text).strip()
            })
            current_text = []

        if not current_text:
            current_start = seg.start
            current_speaker = speaker

        current_text.append(seg.text.strip())
        current_end = seg.end

    if current_text:
        result.append({
            "speaker": current_speaker,
            "start": current_start,
            "end": current_end,
            "text": " ".join(current_text).strip()
        })

    return result


def generate_txt(segments: list) -> str:
    lines = []
    for seg in segments:
        ts = f"[{format_timestamp(seg['start'])} → {format_timestamp(seg['end'])}]"
        lines.append(f"{ts} {seg['speaker']}: {seg['text']}")
    return "\n".join(lines)


def generate_markdown(segments: list, title: str = "Transcription") -> str:
    lines = [f"# {title}\n"]

    prev_speaker = None
    for seg in segments:
        speaker_label = seg["speaker"].replace("SPEAKER_", "Intervenant ")
        ts = f"`{format_timestamp(seg['start'])}`"

        if seg["speaker"] != prev_speaker:
            lines.append(f"\n---\n\n**{speaker_label}** {ts}")
            prev_speaker = seg["speaker"]
        else:
            lines.append(f"\n{ts}")

        lines.append(f"\n{seg['text']}\n")

    return "\n".join(lines)
