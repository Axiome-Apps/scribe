import type { HexColor } from './color'

export interface Project {
  id: string
  name: string
  description: string | null
  color: HexColor | null
  entity_id: string | null
  created_at: string
  updated_at: string
}
