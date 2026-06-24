import type { HexColor } from './color'

export interface Speaker {
  id: string
  name: string
  avatar_color: HexColor | null
  entity_id: string | null
  created_at: string
  updated_at: string
}

export interface TranscriptionSpeaker {
  transcription_id: string
  label: string
  speaker_id: string | null
  entity_color: HexColor | null
}
