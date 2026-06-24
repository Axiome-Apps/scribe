export type MainView =
  | { name: 'empty' }
  | { name: 'transcription'; id: string }
  | { name: 'progress' }
  | { name: 'settings' }
  | { name: 'projects' }
  | { name: 'project-detail'; id: string }
  | { name: 'speakers' }
  | { name: 'speaker-detail'; id: string }
  | { name: 'import-review' }
  | { name: 'batch-import-review' }
  | { name: 'entities' }
  | { name: 'entity-detail'; id: string }

export type AppStatus = 'idle' | 'recording' | 'transcribing'
