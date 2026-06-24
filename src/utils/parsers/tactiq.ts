import type { Segment } from '../../types/transcription'

export interface ParsedImport {
  date: string             // ISO 8601
  duration_seconds: number
  participants: string[]   // noms bruts trouvés dans le header
  segments: Segment[]      // speaker = nom réel
  speakerNames: string[]   // noms uniques dans les segments (source de vérité)
}

// HH:MM:SS → secondes
function timeToSeconds(t: string): number {
  const [h, m, s] = t.split(':').map(Number)
  return h * 3600 + m * 60 + s
}

// "27/02/2026 16:56:38" → Date
function parseFrDateTime(s: string): Date | null {
  const m = s.match(/(\d{2})\/(\d{2})\/(\d{4})\s+(\d{2}):(\d{2}):(\d{2})/)
  if (!m) return null
  return new Date(`${m[3]}-${m[2]}-${m[1]}T${m[4]}:${m[5]}:${m[6]}`)
}

export function parseTactiqMd(content: string): ParsedImport | null {
  const lines = content.split('\n')

  // Date depuis le titre "# DD/MM/YYYY Meeting Transcription"
  let meetingDate: Date | null = null
  const titleMatch = content.match(/^#\s+(\d{2}\/\d{2}\/\d{4})/m)
  if (titleMatch) {
    const [d, mo, y] = titleMatch[1].split('/').map(Number)
    meetingDate = new Date(`${y}-${String(mo).padStart(2, '0')}-${String(d).padStart(2, '0')}T00:00:00`)
  }

  // Heure de démarrage "Meeting started: DD/MM/YYYY HH:MM:SS"
  let startSeconds = 0
  let startDate: Date | null = null
  const startMatch = content.match(/Meeting started:\s+(.+)/)
  if (startMatch) {
    startDate = parseFrDateTime(startMatch[1].trim())
    if (startDate) {
      meetingDate = startDate
      startSeconds = timeToSeconds(
        `${String(startDate.getHours()).padStart(2, '0')}:${String(startDate.getMinutes()).padStart(2, '0')}:${String(startDate.getSeconds()).padStart(2, '0')}`
      )
    }
  }

  if (!meetingDate) return null

  // Durée "Duration: 81 minutes"
  let duration_seconds = 0
  const durMatch = content.match(/Duration:\s+(\d+)\s+minutes?/)
  if (durMatch) duration_seconds = parseInt(durMatch[1]) * 60

  // Participants "Participants: Eva Miller, Galerie Gastou, …"
  let participants: string[] = []
  const partMatch = content.match(/Participants:\s+(.+)/)
  if (partMatch) {
    participants = partMatch[1].split(',').map(s => s.trim()).filter(Boolean)
  }

  // Trouver la section ## Transcript
  const transcriptIdx = lines.findIndex(l => /^##\s+Transcript/.test(l.trim()))
  if (transcriptIdx === -1) return null

  const transcriptLines = lines.slice(transcriptIdx + 1)

  // Regex segment : "HH:MM:SS Speaker Name: texte"
  const segRegex = /^(\d{2}:\d{2}:\d{2})\s+(.+?):\s+(.+)$/
  const rawSegments: { wallSeconds: number; speaker: string; text: string }[] = []

  for (const line of transcriptLines) {
    const m = line.trim().match(segRegex)
    if (!m) continue
    rawSegments.push({
      wallSeconds: timeToSeconds(m[1]),
      speaker: m[2].trim(),
      text: m[3].trim(),
    })
  }

  if (!rawSegments.length) return null

  // Convertir wall-clock → secondes relatives (offset depuis startSeconds)
  // Gérer le cas où les timestamps franchissent minuit
  const segments: Segment[] = rawSegments.map((seg, i) => {
    let rel = seg.wallSeconds - startSeconds
    if (rel < 0) rel += 86400 // correction minuit
    const next = rawSegments[i + 1]
    let end = rel + 5 // durée par défaut si dernier segment
    if (next) {
      let nextRel = next.wallSeconds - startSeconds
      if (nextRel < 0) nextRel += 86400
      end = nextRel
    }
    return { speaker: seg.speaker, start: rel, end, text: seg.text }
  })

  // Noms uniques des speakers présents dans les segments
  const speakerNames = [...new Set(segments.map(s => s.speaker))]

  // Compléter avec les participants qui n'auraient pas parlé
  for (const p of participants) {
    if (!speakerNames.includes(p)) speakerNames.push(p)
  }

  return {
    date: meetingDate.toISOString(),
    duration_seconds: duration_seconds || (segments.at(-1)?.end ?? 0),
    participants,
    segments,
    speakerNames,
  }
}
