<script setup lang="ts">
import { ref, onMounted, watch } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import SpeakerAutocomplete from '../molecules/SpeakerAutocomplete.vue'
import Badge from '../atoms/Badge.vue'
import Button from '../atoms/Button.vue'
import type { TranscriptionRecord } from '../../types/transcription'
import type { TranscriptionSpeaker } from '../../types/speaker'
import type { Project } from '../../types/project'

const props = defineProps<{
  record: TranscriptionRecord
  projectId?: string | null
  selfSpeakerId?: string | null
}>()

const emit = defineEmits<{
  exportMarkdown: []
  delete: []
  updateSpeaker: [id: string, name: string]
}>()

const globalSpeakers = ref<TranscriptionSpeaker[]>([])
const project = ref<Project | null>(null)
const speakersOpen = ref(true)

onMounted(async () => {
  await loadGlobalSpeakers()
  await loadProject()
})

watch(() => props.record.id, async () => {
  await loadGlobalSpeakers()
  await loadProject()
})

async function loadGlobalSpeakers() {
  try {
    globalSpeakers.value = await invoke<TranscriptionSpeaker[]>('get_transcription_speakers', {
      transcriptionId: props.record.id,
    })
  } catch {}
}

async function loadProject() {
  if (!props.projectId) { project.value = null; return }
  try {
    project.value = await invoke<Project>('get_project', { id: props.projectId })
  } catch { project.value = null }
}

async function handleLink(label: string, speakerId: string | null) {
  try {
    await invoke('link_speaker', {
      transcriptionId: props.record.id,
      label,
      speakerId,
    })
    await loadGlobalSpeakers()
  } catch (e) {
    console.error('Erreur lien speaker:', e)
  }
}

function getSpeakerDisplayName(label: string): string {
  const linkedId = getLinkedSpeakerId(label)
  if (linkedId && linkedId === props.selfSpeakerId) return 'Moi'
  return props.record.speakers[label] ?? label
}

function getLinkedSpeakerId(label: string): string | null {
  return globalSpeakers.value.find(s => s.label === label)?.speaker_id ?? null
}

function getEntityColor(label: string): string | null {
  return globalSpeakers.value.find(s => s.label === label)?.entity_color ?? null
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

function formatTime(s: number) {
  const h = Math.floor(s / 3600)
  const m = Math.floor((s % 3600) / 60)
  const sec = Math.floor(s % 60)
  return h > 0
    ? `${String(h).padStart(2, '0')}:${String(m).padStart(2, '0')}:${String(sec).padStart(2, '0')}`
    : `${String(m).padStart(2, '0')}:${String(sec).padStart(2, '0')}`
}
</script>

<template>
  <div class="flex-1 flex flex-col overflow-hidden">
    <!-- En-tête -->
    <div class="px-5 py-3 border-b border-secondary/20 flex items-start justify-between shrink-0">
      <div>
        <div class="text-xs font-medium">{{ formatDate(record.date) }}</div>
        <div class="text-[11px] text-secondary mt-0.5 flex items-center gap-2">
          {{ formatDuration(record.duration_seconds) }} · {{ record.model }} · {{ record.language.toUpperCase() }}
          <Badge v-if="project" :label="project.name" :color="project.color" />
        </div>
      </div>
      <div class="flex gap-1.5">
        <Button variant="ghost" @click="$emit('exportMarkdown')">Export MD</Button>
        <Button variant="ghost" class="text-error/70! hover:text-error! hover:bg-error/10!" @click="$emit('delete')">
          Supprimer
        </Button>
      </div>
    </div>

    <!-- Panel speakers -->
    <div v-if="Object.keys(record.speakers).length" class="border-b border-secondary/20 shrink-0">
      <button
        class="w-full px-5 py-2 flex items-center justify-between text-[11px] text-secondary hover:text-text transition-colors"
        @click="speakersOpen = !speakersOpen"
      >
        <span class="font-medium">Intervenants ({{ Object.keys(record.speakers).length }})</span>
        <span class="text-secondary/50">{{ speakersOpen ? '▲' : '▼' }}</span>
      </button>
      <div v-if="speakersOpen" class="px-5 pb-2.5 flex flex-wrap gap-2">
        <SpeakerAutocomplete
          v-for="(name, id) in record.speakers"
          :key="id"
          :label="id as string"
          :speaker-id="getLinkedSpeakerId(id as string)"
          :speaker-name="name"
          :self-speaker-id="selfSpeakerId"
          :entity-color="getEntityColor(id as string)"
          @link="handleLink"
        />
      </div>
    </div>

    <!-- Segments -->
    <div class="flex-1 overflow-y-auto px-5 py-4 space-y-4">
      <div v-for="(seg, i) in record.segments" :key="i" class="space-y-1">
        <div class="flex items-baseline gap-2">
          <span
            class="text-xs font-semibold"
            :style="getEntityColor(seg.speaker) ? { color: getEntityColor(seg.speaker)! } : {}"
            :class="{ 'text-primary': !getEntityColor(seg.speaker) }"
          >
            {{ getSpeakerDisplayName(seg.speaker) }}
          </span>
          <span class="text-[11px] text-secondary/60 font-mono">
            {{ formatTime(seg.start) }} → {{ formatTime(seg.end) }}
          </span>
        </div>
        <p class="text-sm leading-relaxed">{{ seg.text }}</p>
      </div>
    </div>
  </div>
</template>
