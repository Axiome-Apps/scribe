<script setup lang="ts">
import { ref, onMounted, computed } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'

import { parseTranscript } from './utils/parsers'
import type { ParsedImport, BatchImportFile } from './utils/parsers'
import StatusBadge from './components/atoms/StatusBadge.vue'
import ControlPanel from './components/organisms/ControlPanel.vue'
import TranscriptionView from './components/organisms/TranscriptionView.vue'
import ProgressView from './components/organisms/ProgressView.vue'
import SettingsView from './components/organisms/SettingsView.vue'
import ProjectsView from './components/organisms/ProjectsView.vue'
import ProjectDetailView from './components/organisms/ProjectDetailView.vue'
import SpeakersView from './components/organisms/SpeakersView.vue'
import SpeakerDetailView from './components/organisms/SpeakerDetailView.vue'
import ImportReviewView from './components/organisms/ImportReviewView.vue'
import BatchImportReviewView from './components/organisms/BatchImportReviewView.vue'
import EntitiesView from './components/organisms/EntitiesView.vue'
import EntityDetailView from './components/organisms/EntityDetailView.vue'

import type { MainView, AppStatus } from './types/navigation'
import type { TranscriptionMeta, TranscriptionRecord } from './types/transcription'

interface Settings {
  hf_token?: string
  default_model?: string
  default_language?: string
  self_speaker_id?: string | null
}

// --- État navigation ---
const view = ref<MainView>({ name: 'empty' })
const status = ref<AppStatus>('idle')

// --- Enregistrement ---
const progressTitle = ref('')
const progressLogs = ref<string[]>([])
const progressError = ref<string | null>(null)
const audioLevel = ref(0)
const isMonitoring = ref(false)
const srcSystem = ref(true)
const srcMic = ref(true)

// --- Transcriptions ---
const transcriptions = ref<TranscriptionMeta[]>([])
const currentId = ref<string | null>(null)
const currentRecord = ref<TranscriptionRecord | null>(null)

// --- Options transcription ---
const selModel = ref('large-v3')
const selLang = ref('fr')
const selSpeakers = ref<number | null>(null)
const selProjectId = ref<string | null>(null)
const showTranscribeOptions = ref(false)

// --- Settings ---
const settings = ref<Settings>({})

// --- Import ---
const pendingImport = ref<ParsedImport | null>(null)
const pendingBatchImport = ref<BatchImportFile[]>([])
const importError = ref<string | null>(null)

// --- Init ---
onMounted(async () => {
  await Promise.all([loadList(), syncStatus(), loadSettingsDefaults()])

  await listen<{ message: string }>('transcription:progress', e => {
    const line = e.payload.message.trim()
    progressLogs.value.push(line)
    if (line && (line.codePointAt(0) ?? 0) > 0xFF) {
      progressTitle.value = line
    }
  })

  await listen<number>('recording:level', e => {
    audioLevel.value = e.payload
  })

  await listen<string>('status:changed', async e => {
    status.value = e.payload as AppStatus
    if (e.payload === 'idle') await loadList()
  })
})

// --- Enregistrement ---
async function handleRecord() {
  if (status.value === 'recording') {
    try {
      await invoke('stop_recording')
      status.value = 'idle'
      audioLevel.value = 0
      showTranscribeOptions.value = true
    } catch (e) { alert(`Erreur arrêt: ${e}`) }
  } else {
    try {
      await invoke('start_recording', { system: srcSystem.value, mic: srcMic.value })
      status.value = 'recording'
    } catch (e) { alert(`Erreur démarrage: ${e}`) }
  }
}

async function toggleMonitor() {
  if (isMonitoring.value) {
    await invoke('stop_monitor')
    isMonitoring.value = false
    audioLevel.value = 0
  } else {
    try {
      await invoke('start_monitor', { system: srcSystem.value, mic: srcMic.value })
      isMonitoring.value = true
    } catch (e) { alert(`Erreur moniteur: ${e}`) }
  }
}

async function launchTranscription() {
  view.value = { name: 'progress' }
  progressTitle.value = '🚀 Démarrage de la transcription…'
  progressLogs.value = []
  progressError.value = null
  try {
    const id = await invoke<string>('transcribe', {
      model: selModel.value,
      language: selLang.value,
      numSpeakers: selSpeakers.value,
      projectId: selProjectId.value,
    })
    showTranscribeOptions.value = false
    selProjectId.value = null
    await loadList()
    await openTranscription(id)
  } catch (e) {
    progressError.value = String(e)
  }
}

// --- Liste & transcription ---
async function loadList() {
  try {
    transcriptions.value = await invoke<TranscriptionMeta[]>('list_transcriptions')
  } catch (e) { console.error('Erreur liste:', e) }
}

async function openTranscription(id: string) {
  try {
    currentId.value = id
    currentRecord.value = await invoke<TranscriptionRecord>('get_transcription', { id })
    view.value = { name: 'transcription', id }
  } catch (e) { alert(`Erreur chargement: ${e}`) }
}

const currentProjectId = computed(() => {
  const v = view.value
  if (v.name !== 'transcription') return null
  return transcriptions.value.find(t => t.id === v.id)?.project_id ?? null
})

async function updateSpeaker(speakerId: string, name: string) {
  if (!currentId.value) return
  try {
    await invoke('update_speakers', { id: currentId.value, speakers: { [speakerId]: name || null } })
    currentRecord.value = await invoke<TranscriptionRecord>('get_transcription', { id: currentId.value })
    await loadList()
  } catch (e) { console.error('Erreur speaker:', e) }
}

async function deleteTranscription() {
  if (!currentId.value || !confirm('Supprimer cette transcription ?')) return
  try {
    await invoke('delete_transcription', { id: currentId.value })
    currentId.value = null
    currentRecord.value = null
    view.value = { name: 'empty' }
    await loadList()
  } catch (e) { alert(`Erreur suppression: ${e}`) }
}

function exportMarkdown() {
  if (!currentRecord.value) return
  const blob = new Blob([currentRecord.value.markdown], { type: 'text/markdown' })
  const url = URL.createObjectURL(blob)
  const a = document.createElement('a')
  a.href = url
  a.download = `transcription-${currentId.value}.md`
  a.click()
  URL.revokeObjectURL(url)
}

// --- Import ---
function handleImport() {
  importError.value = null
  const input = document.createElement('input')
  input.type = 'file'
  input.accept = '.md,.txt'
  input.multiple = true
  input.style.display = 'none'
  document.body.appendChild(input)
  input.addEventListener('change', async () => {
    document.body.removeChild(input)
    const files = Array.from(input.files ?? [])
    if (!files.length) return

    const results: BatchImportFile[] = await Promise.all(
      files.map(async f => {
        try {
          const content = await f.text()
          const parsed = parseTranscript(content)
          return { filename: f.name, parsed, error: parsed ? null : 'Format non reconnu' }
        } catch (e) {
          return { filename: f.name, parsed: null, error: String(e) }
        }
      })
    )

    if (files.length === 1) {
      const first = results[0]
      if (!first.parsed) { importError.value = 'Format non reconnu. Formats supportés : Tactiq, Read.ai.'; return }
      pendingImport.value = first.parsed
      view.value = { name: 'import-review' }
    } else {
      pendingBatchImport.value = results
      view.value = { name: 'batch-import-review' }
    }
  })
  input.click()
}

async function handleImportConfirm(transcriptionId: string) {
  pendingImport.value = null
  await loadList()
  await openTranscription(transcriptionId)
}

async function handleBatchImportConfirm(ids: string[]) {
  pendingBatchImport.value = []
  await loadList()
  if (ids.length === 1) await openTranscription(ids[0])
  else view.value = { name: 'empty' }
}

// --- Settings ---
async function openSettings() {
  try { settings.value = await invoke<Settings>('get_settings') } catch {}
  view.value = { name: 'settings' }
}

async function saveSettings() {
  try {
    await invoke('save_settings', { settings: settings.value })
    // Recharge pour avoir self_speaker_id à jour en mémoire
    settings.value = await invoke<Settings>('get_settings')
    view.value = { name: 'empty' }
  } catch (e) { alert(`Erreur sauvegarde: ${e}`) }
}

async function loadSettingsDefaults() {
  try {
    const s = await invoke<Settings>('get_settings')
    if (s.default_model) selModel.value = s.default_model
    if (s.default_language) selLang.value = s.default_language
    settings.value = s
  } catch {}
}

async function syncStatus() {
  try {
    const { status: s } = await invoke<{ status: AppStatus }>('get_status')
    status.value = s
  } catch {}
}

function formatDate(iso: string) {
  return new Date(iso).toLocaleString('fr-FR', {
    day: '2-digit', month: '2-digit', year: 'numeric',
    hour: '2-digit', minute: '2-digit',
  })
}

function formatDuration(s: number) {
  const h = Math.floor(s / 3600)
  const m = Math.floor((s % 3600) / 60)
  const sec = Math.floor(s % 60)
  if (h > 0) return `${h}h${String(m).padStart(2, '0')}`
  if (m > 0) return `${m}min${String(sec).padStart(2, '0')}s`
  return `${sec}s`
}

function isActive(name: MainView['name']): boolean {
  return view.value.name === name
}
</script>

<template>
  <div class="bg-background text-text h-screen flex flex-col overflow-hidden font-sans text-sm select-none">

    <!-- Header -->
    <header class="flex items-center justify-between px-4 py-2.5 border-b border-secondary/20 shrink-0">
      <div class="flex items-center gap-2.5">
        <div class="w-5 h-5 rounded bg-primary flex items-center justify-center">
          <span class="text-background text-[10px] font-bold">S</span>
        </div>
        <span class="font-semibold text-xs tracking-wide">Scribe</span>
      </div>
      <StatusBadge :status="status" />
    </header>

    <!-- Body -->
    <div class="flex flex-1 overflow-hidden">

      <!-- Sidebar -->
      <aside class="w-64 border-r border-secondary/20 flex flex-col shrink-0 overflow-hidden">

        <!-- Contrôle enregistrement -->
        <ControlPanel
          :status="status"
          :audio-level="audioLevel"
          :is-monitoring="isMonitoring"
          :src-system="srcSystem"
          :src-mic="srcMic"
          :show-transcribe-options="showTranscribeOptions"
          :sel-model="selModel"
          :sel-lang="selLang"
          :sel-speakers="selSpeakers"
          :sel-project-id="selProjectId"
          @record="handleRecord"
          @toggle-monitor="toggleMonitor"
          @update:src-system="srcSystem = $event"
          @update:src-mic="srcMic = $event"
          @update:sel-model="selModel = $event"
          @update:sel-lang="selLang = $event"
          @update:sel-speakers="selSpeakers = $event"
          @update:sel-project-id="selProjectId = $event"
          @transcribe="launchTranscription"
        />

        <!-- Navigation globale -->
        <div class="px-1.5 py-2 border-b border-secondary/20">
          <button
            class="w-full text-left px-2.5 py-1.5 rounded-lg text-xs transition-colors flex items-center gap-2"
            :class="isActive('entities') ? 'bg-primary/10 text-primary' : 'text-secondary hover:bg-secondary/10 hover:text-text'"
            @click="view = { name: 'entities' }"
          >
            <span>🏢</span> Entités
          </button>
          <button
            class="w-full text-left px-2.5 py-1.5 rounded-lg text-xs transition-colors flex items-center gap-2"
            :class="isActive('projects') ? 'bg-primary/10 text-primary' : 'text-secondary hover:bg-secondary/10 hover:text-text'"
            @click="view = { name: 'projects' }"
          >
            <span>📁</span> Projets
          </button>
          <button
            class="w-full text-left px-2.5 py-1.5 rounded-lg text-xs transition-colors flex items-center gap-2"
            :class="isActive('speakers') ? 'bg-primary/10 text-primary' : 'text-secondary hover:bg-secondary/10 hover:text-text'"
            @click="view = { name: 'speakers' }"
          >
            <span>👤</span> Intervenants
          </button>
        </div>

        <!-- Historique récent -->
        <div class="flex-1 overflow-y-auto">
          <div class="px-3 pt-3 pb-1 text-[10px] text-secondary font-semibold uppercase tracking-wider">
            Historique
          </div>
          <div class="px-1.5 pb-3 space-y-0.5">
            <div v-if="!transcriptions.length" class="text-xs text-secondary/50 text-center py-6">
              Aucune transcription
            </div>
            <button
              v-for="t in transcriptions"
              :key="t.id"
              class="w-full text-left px-2.5 py-2 rounded-lg transition-colors"
              :class="view.name === 'transcription' && view.id === t.id ? 'bg-primary/10 text-primary' : 'hover:bg-secondary/10'"
              @click="openTranscription(t.id)"
            >
              <div class="text-xs font-medium truncate">{{ formatDate(t.date) }}</div>
              <div class="text-[11px] text-secondary/70 mt-0.5">
                {{ formatDuration(t.duration_seconds) }} · {{ Object.keys(t.speakers).length }} speaker{{ Object.keys(t.speakers).length > 1 ? 's' : '' }}
              </div>
            </button>
          </div>
        </div>

        <!-- Footer -->
        <div class="p-2 border-t border-secondary/20 space-y-0.5">
          <button
            class="w-full text-left text-xs px-2.5 py-1.5 rounded hover:bg-secondary/10 transition-colors text-secondary hover:text-text"
            @click="handleImport"
          >
            ↑ Importer
          </button>
          <p v-if="importError" class="text-[10px] text-error px-2.5 pb-1">{{ importError }}</p>
          <button
            class="w-full text-left text-xs px-2.5 py-1.5 rounded hover:bg-secondary/10 transition-colors"
            :class="isActive('settings') ? 'text-primary' : 'text-secondary hover:text-text'"
            @click="openSettings"
          >
            ⚙ Paramètres
          </button>
        </div>
      </aside>

      <!-- Zone principale -->
      <main class="flex-1 overflow-hidden flex flex-col">

        <div v-if="view.name === 'empty'" class="flex-1 flex items-center justify-center">
          <div class="text-center space-y-2">
            <div class="text-5xl opacity-15">🎙</div>
            <p class="text-xs text-secondary">Sélectionnez une transcription</p>
          </div>
        </div>

        <TranscriptionView
          v-else-if="view.name === 'transcription' && currentRecord"
          :record="currentRecord"
          :project-id="currentProjectId"
          :self-speaker-id="settings.self_speaker_id"
          @export-markdown="exportMarkdown"
          @delete="deleteTranscription"
          @update-speaker="updateSpeaker"
        />

        <ProgressView
          v-else-if="view.name === 'progress'"
          :title="progressTitle"
          :error="progressError"
          @back="view = { name: 'empty' }; showTranscribeOptions = true"
        />

        <SettingsView
          v-else-if="view.name === 'settings'"
          v-model="settings"
          @save="saveSettings"
          @cancel="view = { name: 'empty' }"
        />

        <EntitiesView
          v-else-if="view.name === 'entities'"
          @open-entity="view = { name: 'entity-detail', id: $event }"
        />

        <EntityDetailView
          v-else-if="view.name === 'entity-detail'"
          :entity-id="view.id"
          @back="view = { name: 'entities' }"
          @open-project="view = { name: 'project-detail', id: $event }"
          @open-speaker="view = { name: 'speaker-detail', id: $event }"
        />

        <ProjectsView
          v-else-if="view.name === 'projects'"
          @open-project="view = { name: 'project-detail', id: $event }"
        />

        <ProjectDetailView
          v-else-if="view.name === 'project-detail'"
          :project-id="view.id"
          @back="view = { name: 'projects' }"
          @open-transcription="openTranscription"
        />

        <SpeakersView
          v-else-if="view.name === 'speakers'"
          @open-speaker="view = { name: 'speaker-detail', id: $event }"
        />

        <SpeakerDetailView
          v-else-if="view.name === 'speaker-detail'"
          :speaker-id="view.id"
          @back="view = { name: 'speakers' }"
          @open-transcription="openTranscription"
        />

        <ImportReviewView
          v-else-if="view.name === 'import-review' && pendingImport"
          :parsed="pendingImport"
          @confirm="handleImportConfirm"
          @cancel="view = { name: 'empty' }; pendingImport = null"
        />
        <BatchImportReviewView
          v-else-if="view.name === 'batch-import-review' && pendingBatchImport.length"
          :files="pendingBatchImport"
          @confirm="handleBatchImportConfirm"
          @cancel="view = { name: 'empty' }; pendingBatchImport = []"
        />

      </main>
    </div>
  </div>
</template>
