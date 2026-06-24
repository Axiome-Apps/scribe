<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import Button from '../atoms/Button.vue'
import ImportSpeakerRow from '../molecules/ImportSpeakerRow.vue'
import ProjectPicker from '../molecules/ProjectPicker.vue'
import type { SpeakerImportState } from '../molecules/ImportSpeakerRow.vue'
import type { ParsedImport } from '../../utils/parsers/tactiq'
import type { Speaker } from '../../types/speaker'

const props = defineProps<{ parsed: ParsedImport }>()
const emit = defineEmits<{
  confirm: [transcriptionId: string]
  cancel: []
}>()

const speakerStates = ref<SpeakerImportState[]>([])
const projectId = ref<string | null>(null)
const isImporting = ref(false)
const error = ref<string | null>(null)

onMounted(async () => {
  // Charger les speakers globaux pour détecter les correspondances exactes
  let globalSpeakers: Speaker[] = []
  try {
    globalSpeakers = await invoke<Speaker[]>('list_global_speakers')
  } catch {}

  speakerStates.value = props.parsed.speakerNames.map(name => {
    const match = globalSpeakers.find(s => s.name.toLowerCase() === name.toLowerCase()) ?? null
    return {
      label: name,
      proposedName: name,
      action: match ? 'link' : 'create',
      linkedSpeakerId: match?.id ?? null,
      existingMatch: match,
    }
  })
})

function updateSpeaker(idx: number, state: SpeakerImportState) {
  speakerStates.value[idx] = state
}

async function handleConfirm() {
  isImporting.value = true
  error.value = null

  try {
    // Construire le speakers map pour le JSON (label → display_name local)
    const speakers: Record<string, string | null> = {}
    for (const s of speakerStates.value) {
      speakers[s.label] = s.action !== 'skip' ? s.proposedName : null
    }

    const record = {
      id: crypto.randomUUID(),
      date: props.parsed.date,
      duration_seconds: props.parsed.duration_seconds,
      audio_file: '',
      model: 'import',
      language: 'fr',
      speakers,
      segments: props.parsed.segments,
      txt: props.parsed.segments.map(s => `${s.speaker}: ${s.text}`).join('\n'),
      markdown: buildMarkdown(props.parsed, speakers),
    }

    const transcriptionId: string = await invoke('import_transcription', { record })

    // Assigner le projet si sélectionné
    if (projectId.value) {
      await invoke('assign_project', { transcriptionId, projectId: projectId.value })
    }

    // Créer / lier les global speakers
    for (const s of speakerStates.value) {
      if (s.action === 'skip') continue

      let speakerId = s.linkedSpeakerId

      if (s.action === 'create') {
        const created: Speaker = await invoke('create_global_speaker', {
          name: s.proposedName.trim() || s.label,
          avatarColor: null,
        })
        speakerId = created.id
      }

      if (speakerId) {
        await invoke('link_speaker', {
          transcriptionId,
          label: s.label,
          speakerId,
        })
      }
    }

    emit('confirm', transcriptionId)
  } catch (e) {
    error.value = String(e)
  } finally {
    isImporting.value = false
  }
}

function buildMarkdown(parsed: ParsedImport, speakers: Record<string, string | null>): string {
  const date = new Date(parsed.date).toLocaleString('fr-FR', {
    day: '2-digit', month: '2-digit', year: 'numeric',
    hour: '2-digit', minute: '2-digit',
  })
  const lines = [`# Transcription — ${date}`, '']
  let lastSpeaker = ''
  for (const seg of parsed.segments) {
    const displayName = speakers[seg.speaker] ?? seg.speaker
    if (displayName !== lastSpeaker) {
      lines.push(`\n**${displayName}**`)
      lastSpeaker = displayName
    }
    lines.push(seg.text)
  }
  return lines.join('\n')
}

function formatDate(iso: string) {
  return new Date(iso).toLocaleString('fr-FR', {
    day: '2-digit', month: '2-digit', year: 'numeric',
    hour: '2-digit', minute: '2-digit',
  })
}

function formatDuration(s: number) {
  const m = Math.floor(s / 60)
  return m > 60 ? `${Math.floor(m / 60)}h${String(m % 60).padStart(2, '0')}` : `${m}min`
}
</script>

<template>
  <div class="flex-1 overflow-y-auto">
    <div class="max-w-lg mx-auto px-6 py-6 space-y-5">
      <!-- En-tête -->
      <div>
        <h2 class="text-sm font-semibold">Importer une transcription</h2>
        <div class="text-[11px] text-secondary mt-1">
          {{ formatDate(parsed.date) }} · {{ formatDuration(parsed.duration_seconds) }} · {{ parsed.segments.length }} segments
        </div>
      </div>

      <!-- Projet -->
      <div class="space-y-1">
        <span class="text-xs font-medium text-secondary">Projet</span>
        <ProjectPicker v-model="projectId" />
      </div>

      <!-- Intervenants -->
      <div class="space-y-1">
        <span class="text-xs font-medium text-secondary">Intervenants trouvés</span>
        <p class="text-[11px] text-secondary/60">
          Choisissez comment enregistrer chaque participant.
        </p>
        <div class="bg-secondary/5 border border-secondary/20 rounded-xl px-3 mt-2">
          <ImportSpeakerRow
            v-for="(s, i) in speakerStates"
            :key="s.label"
            :state="s"
            @update="updateSpeaker(i, $event)"
          />
        </div>
      </div>

      <!-- Erreur -->
      <p v-if="error" class="text-xs text-error bg-error/10 rounded px-3 py-2">{{ error }}</p>

      <!-- Actions -->
      <div class="flex gap-2">
        <Button :disabled="isImporting" @click="handleConfirm">
          {{ isImporting ? 'Import en cours…' : 'Importer' }}
        </Button>
        <Button variant="ghost" :disabled="isImporting" @click="emit('cancel')">Annuler</Button>
      </div>
    </div>
  </div>
</template>
