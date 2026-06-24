import type { ParsedImport } from './tactiq'
import type { Segment } from '../../types/transcription'

// M:SS ou H:MM:SS → secondes
function timeToSeconds(t: string): number {
  const parts = t.split(':').map(Number)
  if (parts.length === 2) return parts[0] * 60 + parts[1]
  return parts[0] * 3600 + parts[1] * 60 + parts[2]
}

function parseMeetingDate(s: string): Date | null {
  const MONTHS: Record<string, number> = {
    'janv': 0, 'janvier': 0, 'jan': 0, 'january': 0,
    'fevr': 1, 'févr': 1, 'février': 1, 'feb': 1, 'february': 1,
    'mars': 2, 'mar': 2, 'march': 2,
    'avr': 3, 'avril': 3, 'apr': 3, 'april': 3,
    'mai': 4, 'may': 4,
    'juin': 5, 'jun': 5, 'june': 5,
    'juil': 6, 'juillet': 6, 'jul': 6, 'july': 6,
    'aout': 7, 'août': 7, 'aug': 7, 'august': 7,
    'sept': 8, 'septembre': 8, 'sep': 8, 'september': 8,
    'oct': 9, 'octobre': 9, 'october': 9,
    'nov': 10, 'novembre': 10, 'november': 10,
    'dec': 11, 'déc': 11, 'décembre': 11, 'december': 11,
  }
  const m1 = s.match(/(\d{1,2})\s+([\w\u00C0-\u024F.]+)\s+(\d{4})/i)
  if (m1) {
    const month = MONTHS[m1[2].replace(/\./g, '').toLowerCase()]
    if (month !== undefined) return new Date(parseInt(m1[3]), month, parseInt(m1[1]))
  }
  const m2 = s.match(/([a-zA-Z]+)\s+(\d{1,2}),?\s+(\d{4})/i)
  if (m2) {
    const month = MONTHS[m2[1].toLowerCase()]
    if (month !== undefined) return new Date(parseInt(m2[3]), month, parseInt(m2[2]))
  }
  return null
}

export function parseReadAiMd(content: string): ParsedImport | null {
  // Format Read.ai : chaque segment est sur une ligne \n
  // avec \r séparant le nom du speaker et le texte :
  //   "M:SS - Speaker Name\rtexte du segment\n"
  const lines = content.split('\n')

  // Date dans les 10 premières lignes
  let meetingDate: Date = new Date()
  for (const line of lines.slice(0, 10)) {
    const d = parseMeetingDate(line.trim())
    if (d) { meetingDate = d; break }
  }

  // Regex sur la partie avant le \r (ou toute la ligne si pas de \r)
  const headerRegex = /^(\d{1,2}:\d{2}(?::\d{2})?)\s*-\s*(.+)$/

  const segments: Segment[] = []

  for (let i = 0; i < lines.length; i++) {
    const line = lines[i]
    // Séparer à \r : partie gauche = "M:SS - Speaker", partie droite = texte
    const crIdx = line.indexOf('\r')
    const header = crIdx !== -1 ? line.slice(0, crIdx) : line
    const text = crIdx !== -1 ? line.slice(crIdx + 1).trim() : ''

    const m = header.trim().match(headerRegex)
    if (!m) continue

    const start = timeToSeconds(m[1])
    const speaker = m[2].trim()
    // Si pas de \r, le texte est absent (segment vide de Read.ai)
    if (!text) continue

    const prev = segments.at(-1)
    if (prev && prev.end === prev.start + 5) prev.end = start

    segments.push({ speaker, start, end: start + 5, text })
  }

  if (!segments.length) return null

  const speakerNames = [...new Set(segments.map(s => s.speaker))]

  return {
    date: meetingDate.toISOString(),
    duration_seconds: segments.at(-1)?.end ?? 0,
    participants: speakerNames,
    segments,
    speakerNames,
  }
}
