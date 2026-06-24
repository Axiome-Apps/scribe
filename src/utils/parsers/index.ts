import { parseTactiqMd } from './tactiq'
import { parseReadAiMd } from './readai'
import type { ParsedImport } from './tactiq'

export type { ParsedImport }

export interface BatchImportFile {
  filename: string
  parsed: ParsedImport | null
  error: string | null
}

export function parseTranscript(content: string): ParsedImport | null {
  // Tactiq : entête "# DD/MM/YYYY" ou marqueur "Meeting started:"
  if (/^#\s+\d{2}\/\d{2}\/\d{4}/m.test(content) || content.includes('Meeting started:')) {
    return parseTactiqMd(content)
  }
  // Read.ai : timestamps relatifs "M:SS - " ou "MM:SS - "
  if (/^\d{1,2}:\d{2}\s*-\s*\S/m.test(content)) {
    return parseReadAiMd(content)
  }
  // Tentative brute force sur les deux
  return parseTactiqMd(content) ?? parseReadAiMd(content)
}
