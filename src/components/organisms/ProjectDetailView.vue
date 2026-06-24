<script setup lang="ts">
import { ref, onMounted, watch } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import Button from '../atoms/Button.vue'
import EntityPicker from '../molecules/EntityPicker.vue'
import type { Project } from '../../types/project'
import type { TranscriptionIndex } from '../../types/transcription'

const props = defineProps<{ projectId: string }>()
const emit = defineEmits<{
  back: []
  openTranscription: [id: string]
}>()

const project = ref<Project | null>(null)
const transcriptions = ref<TranscriptionIndex[]>([])
const editing = ref(false)
const form = ref({ name: '', description: '', color: '', entityId: null as string | null })

const COLORS = ['#7C3AED', '#2563EB', '#059669', '#D97706', '#DC2626', '#DB2777']

onMounted(load)
watch(() => props.projectId, load)

async function load() {
  try {
    project.value = await invoke<Project>('get_project', { id: props.projectId })
    transcriptions.value = await invoke<TranscriptionIndex[]>('list_transcriptions_by_project', {
      projectId: props.projectId,
    })
    if (project.value) {
      form.value = {
        name: project.value.name,
        description: project.value.description ?? '',
        color: project.value.color ?? '',
        entityId: project.value.entity_id,
      }
    }
  } catch {}
}

async function saveEdit() {
  if (!form.value.name.trim()) return
  try {
    project.value = await invoke<Project>('update_project', {
      id: props.projectId,
      name: form.value.name.trim(),
      description: form.value.description.trim() || null,
      color: form.value.color || null,
      entityId: form.value.entityId,
    })
    editing.value = false
  } catch {}
}

function formatDate(iso: string) {
  return new Date(iso).toLocaleString('fr-FR', {
    day: '2-digit', month: '2-digit', year: 'numeric',
    hour: '2-digit', minute: '2-digit',
  })
}

function formatDuration(s: number) {
  const m = Math.floor(s / 60)
  return m > 0 ? `${m}min` : `${Math.floor(s)}s`
}
</script>

<template>
  <div class="flex-1 overflow-y-auto">
    <div class="max-w-lg mx-auto px-6 py-6 space-y-4">
      <!-- Header -->
      <div class="flex items-center gap-3">
        <button class="text-secondary hover:text-text text-xs" @click="emit('back')">← Projets</button>
      </div>

      <div v-if="project">
        <!-- Titre projet -->
        <div v-if="!editing" class="flex items-center gap-3">
          <div
            class="w-3 h-3 rounded-full shrink-0"
            :style="project.color ? { backgroundColor: project.color } : { backgroundColor: 'var(--color-secondary)' }"
          />
          <div class="flex-1">
            <h2 class="text-sm font-semibold">{{ project.name }}</h2>
            <p v-if="project.description" class="text-[11px] text-secondary">{{ project.description }}</p>
          </div>
          <Button variant="ghost" @click="editing = true">Modifier</Button>
        </div>

        <!-- Formulaire édition -->
        <div v-else class="space-y-2 bg-secondary/5 border border-secondary/20 rounded-xl p-4">
          <input
            v-model="form.name"
            type="text"
            class="w-full bg-secondary/10 border border-secondary/20 rounded px-3 py-1.5 text-xs focus:outline-none focus:border-primary/50"
          />
          <input
            v-model="form.description"
            type="text"
            placeholder="Description"
            class="w-full bg-secondary/10 border border-secondary/20 rounded px-3 py-1.5 text-xs focus:outline-none focus:border-primary/50"
          />
          <div class="space-y-1">
            <span class="text-[11px] text-secondary">Entité</span>
            <EntityPicker v-model="form.entityId" />
          </div>
          <div class="flex items-center gap-2">
            <button
              v-for="c in COLORS"
              :key="c"
              class="w-4 h-4 rounded-full transition-transform hover:scale-110"
              :style="{ backgroundColor: c, boxShadow: form.color === c ? `0 0 0 2px var(--color-background), 0 0 0 4px ${c}` : 'none' }"
              @click="form.color = form.color === c ? '' : c"
            />
          </div>
          <div class="flex gap-2">
            <Button @click="saveEdit">Enregistrer</Button>
            <Button variant="ghost" @click="editing = false">Annuler</Button>
          </div>
        </div>

        <!-- Transcriptions du projet -->
        <div class="mt-4 space-y-2">
          <div class="text-[10px] text-secondary font-semibold uppercase tracking-wider">
            Transcriptions ({{ transcriptions.length }})
          </div>
          <div v-if="!transcriptions.length" class="text-xs text-secondary/50 py-4 text-center">
            Aucune transcription dans ce projet
          </div>
          <button
            v-for="t in transcriptions"
            :key="t.id"
            class="w-full text-left px-3 py-2.5 rounded-xl hover:bg-secondary/5 transition-colors"
            @click="emit('openTranscription', t.id)"
          >
            <div class="text-xs font-medium">{{ formatDate(t.date) }}</div>
            <div class="text-[11px] text-secondary">{{ formatDuration(t.duration_seconds) }} · {{ t.model }} · {{ t.language.toUpperCase() }}</div>
          </button>
        </div>
      </div>
    </div>
  </div>
</template>
