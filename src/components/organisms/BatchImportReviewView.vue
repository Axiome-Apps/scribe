<script setup lang="ts">
import { ref, onMounted, computed } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import Button from '../atoms/Button.vue'
import ImportSpeakerRow from '../molecules/ImportSpeakerRow.vue'
import ProjectPicker from '../molecules/ProjectPicker.vue'
import type { SpeakerImportState } from '../molecules/ImportSpeakerRow.vue'
import type { BatchImportFile, ParsedImport } from '../../utils/parsers'
import type { Speaker } from '../../types/speaker'

const props = defineProps<{ files: BatchImportFile[] }>()
const emit = defineEmits<{
  confirm: [ids: string[]]
  cancel: []
}>()

const speakerStates = ref<SpeakerImportState[]>([])
const projectId = ref<string | null>(null)
const isImporting = ref(false)
const error = ref<string | null>(null)
const progress = ref<{ done: number; total: number } | null>(null)

const validFiles = computed(() => props.files.filter(f => f.parsed !== null))
const invalidFiles = computed(() => props.files.filter(f => f.parsed === null))

onMounted(async () => {
  let globalSpeakers: Speaker[] = []
  try {
    globalSpeakers = await invoke<Speaker[]>('list_global_speakers')
  } catch {}

  // Dédupliquer les speakers par nom (insensible à la casse) sur tous les imports valides
  const seen = new Map<string, string>() // lowercase → original
  for (const f of validFiles.value) {
    for (const name of f.parsed!.speakerNames) {
      const key = name.toLowerCase()
      if (!seen.has(key)) seen.set(key, name)
    }
  }

  speakerStates.value = [...seen.values()].map(name => {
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
  progress.value = { done: 0, total: validFiles.value.length }
  const ids: string[] = []

  try {
    // Résoudre les speakers une seule fois (créer ceux qui n'existent pas encore)
    const speakerIdMap = new Map<string, string | null>() // name.toLowerCase() → speakerId
    for (const s of speakerStates.value) {
      if (s.action === 'skip') {
        speakerIdMap.set(s.label.toLowerCase(), null)
        continue
      }
      if (s.action === 'link' && s.linkedSpeakerId) {
        speakerIdMap.set(s.label.toLowerCase(), s.linkedSpeakerId)
        continue
      }
      // create
      const created: Speaker = await invoke('create_global_speaker', {
        name: s.proposedName.trim() || s.label,
        avatarColor: null,
      })
      speakerIdMap.set(s.label.toLowerCase(), created.id)
    }

    // Importer chaque fichier
    for (const f of validFiles.value) {
      const parsed = f.parsed!
      const speakers: Record<string, string | null> = {}
      for (const name of parsed.speakerNames) {
        const state = speakerStates.value.find(s => s.label.toLowerCase() === name.toLowerCase())
        speakers[name] = state?.action !== 'skip' ? (state?.proposedName ?? name) : null
      }

      const record = {
        id: crypto.randomUUID(),
        date: parsed.date,
        duration_seconds: parsed.duration_seconds,
        audio_file: '',
        model: 'import',
        language: 'fr',
        speakers,
        segments: parsed.segments,
        txt: parsed.segments.map(s => `${s.speaker}: ${s.text}`).join('\n'),
        markdown: buildMarkdown(parsed, speakers),
      }

      const transcriptionId: string = await invoke('import_transcription', { record })
      ids.push(transcriptionId)

      if (projectId.value) {
        await invoke('assign_project', { transcriptionId, projectId: projectId.value })
      }

      // Lier les speakers globaux pour cette transcription
      for (const name of parsed.speakerNames) {
        const speakerId = speakerIdMap.get(name.toLowerCase())
        if (speakerId) {
          await invoke('link_speaker', { transcriptionId, label: name, speakerId })
        }
      }

      progress.value!.done++
    }

    emit('confirm', ids)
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
  return new Date(iso).toLocaleDateString('fr-FR', {
    day: '2-digit', month: '2-digit', year: 'numeric',
  })
}

function formatDuration(s: number) {
  const m = Math.floor(s / 60)
  return m >= 60 ? `${Math.floor(m / 60)}h${String(m % 60).padStart(2, '0')}` : `${m}min`
}
</script>

<template>
  <div class="flex-1 overflow-y-auto">
    <div class="max-w-lg mx-auto px-6 py-6 space-y-5">
      <div>
        <h2 class="text-sm font-semibold">Import groupé</h2>
        <div class="text-[11px] text-secondary mt-1">
          {{ validFiles.length }} fichier{{ validFiles.length !== 1 ? 's' : '' }} valide{{ validFiles.length !== 1 ? 's' : '' }}
          <span v-if="invalidFiles.length" class="text-error"> · {{ invalidFiles.length }} non reconnu{{ invalidFiles.length !== 1 ? 's' : '' }}</span>
        </div>
      </div>

      <!-- Liste des fichiers -->
      <div class="bg-secondary/5 border border-secondary/20 rounded-xl overflow-hidden">
        <div
          v-for="f in files"
          :key="f.filename"
          class="flex items-center gap-3 px-3 py-2 border-b border-secondary/10 last:border-0"
        >
          <span :class="f.parsed ? 'text-success' : 'text-error'" class="text-xs shrink-0">
            {{ f.parsed ? '✓' : '✗' }}
          </span>
          <span class="text-xs flex-1 truncate" :title="f.filename">{{ f.filename }}</span>
          <span v-if="f.parsed" class="text-[11px] text-secondary shrink-0">
            {{ formatDate(f.parsed.date) }} · {{ formatDuration(f.parsed.duration_seconds) }}
          </span>
          <span v-else class="text-[11px] text-error/70 shrink-0">Format non reconnu</span>
        </div>
      </div>

      <!-- Projet -->
      <div v-if="validFiles.length" class="space-y-1">
        <span class="text-xs font-medium text-secondary">Projet (s'applique à tous)</span>
        <ProjectPicker v-model="projectId" />
      </div>

      <!-- Speakers dédupliqués -->
      <div v-if="speakerStates.length" class="space-y-1">
        <span class="text-xs font-medium text-secondary">Intervenants</span>
        <p class="text-[11px] text-secondary/60">
          {{ speakerStates.length }} nom{{ speakerStates.length !== 1 ? 's' : '' }} unique{{ speakerStates.length !== 1 ? 's' : '' }} sur l'ensemble des fichiers.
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

      <!-- Progression -->
      <div v-if="progress" class="text-xs text-secondary">
        {{ progress.done }} / {{ progress.total }} importé{{ progress.done !== 1 ? 's' : '' }}…
      </div>

      <!-- Erreur -->
      <p v-if="error" class="text-xs text-error bg-error/10 rounded px-3 py-2">{{ error }}</p>

      <!-- Actions -->
      <div v-if="validFiles.length" class="flex gap-2">
        <Button :disabled="isImporting" @click="handleConfirm">
          {{ isImporting ? `Import en cours… (${progress?.done}/${progress?.total})` : `Importer ${validFiles.length} transcription${validFiles.length !== 1 ? 's' : ''}` }}
        </Button>
        <Button variant="ghost" :disabled="isImporting" @click="emit('cancel')">Annuler</Button>
      </div>
      <div v-else class="flex gap-2">
        <Button variant="ghost" @click="emit('cancel')">Fermer</Button>
      </div>
    </div>
  </div>
</template>
