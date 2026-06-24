import type { HexColor } from './color'

export interface Entity {
  id: string
  name: string
  description: string | null
  color: HexColor | null
  created_at: string
  updated_at: string
}
