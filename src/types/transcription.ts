export interface Segment {
  speaker: string
  start: number
  end: number
  text: string
}

export interface TranscriptionRecord {
  id: string
  date: string
  duration_seconds: number
  model: string
  language: string
  speakers: Record<string, string | null>
  segments: Segment[]
  txt: string
  markdown: string
}

export interface TranscriptionMeta {
  id: string
  date: string
  duration_seconds: number
  model: string
  language: string
  speaker_count: number
  speakers: Record<string, string | null>
  project_id: string | null
}

export interface TranscriptionIndex {
  id: string
  project_id: string | null
  date: string
  duration_seconds: number
  model: string
  language: string
  indexed_at: string
}
