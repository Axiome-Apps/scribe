<script setup lang="ts">
import { ref, onMounted, watch } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import Button from '../atoms/Button.vue'
import EntityPicker from '../molecules/EntityPicker.vue'
import type { Speaker } from '../../types/speaker'
import type { TranscriptionIndex } from '../../types/transcription'

const props = defineProps<{ speakerId: string }>()
const emit = defineEmits<{
  back: []
  openTranscription: [id: string]
}>()

const speaker = ref<Speaker | null>(null)
const transcriptions = ref<TranscriptionIndex[]>([])
const editing = ref(false)
const editName = ref('')
const editEntityId = ref<string | null>(null)

const merging = ref(false)
const mergeQuery = ref('')
const mergeCandidates = ref<Speaker[]>([])
const mergeTarget = ref<Speaker | null>(null)
let mergeTimeout: ReturnType<typeof setTimeout> | null = null

onMounted(load)
watch(() => props.speakerId, load)

async function load() {
  try {
    speaker.value = await invoke<Speaker>('get_global_speaker', { id: props.speakerId })
    transcriptions.value = await invoke<TranscriptionIndex[]>('list_transcriptions_by_speaker', {
      speakerId: props.speakerId,
    })
    if (speaker.value) {
      editName.value = speaker.value.name
      editEntityId.value = speaker.value.entity_id
    }
  } catch {}
}

async function saveEdit() {
  const name = editName.value.trim()
  if (!name) return
  try {
    speaker.value = await invoke<Speaker>('update_global_speaker', {
      id: props.speakerId,
      name,
      avatarColor: speaker.value?.avatar_color ?? null,
      entityId: editEntityId.value,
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

function initials(name: string): string {
  return name.split(' ').map(w => w[0]).join('').toUpperCase().slice(0, 2)
}

async function onMergeInput() {
  if (mergeTimeout) clearTimeout(mergeTimeout)
  if (!mergeQuery.value.trim()) { mergeCandidates.value = []; return }
  mergeTimeout = setTimeout(async () => {
    try {
      const results = await invoke<Speaker[]>('search_global_speakers', { query: mergeQuery.value })
      mergeCandidates.value = results.filter(s => s.id !== props.speakerId)
    } catch {}
  }, 150)
}

async function confirmMerge() {
  if (!mergeTarget.value) return
  // mergeTarget est absorbé dans le speaker courant (source = mergeTarget, target = current)
  if (!confirm(`Fusionner "${mergeTarget.value.name}" dans "${speaker.value?.name}" ? Cette action est irréversible.`)) return
  try {
    await invoke('merge_global_speakers', {
      targetId: props.speakerId,
      sourceId: mergeTarget.value.id,
    })
    merging.value = false
    mergeQuery.value = ''
    mergeTarget.value = null
    await load()
  } catch (e) {
    console.error('Erreur fusion:', e)
  }
}
</script>

<template>
  <div class="flex-1 overflow-y-auto">
    <div class="max-w-lg mx-auto px-6 py-6 space-y-4">
      <!-- Breadcrumb -->
      <button class="text-secondary hover:text-text text-xs" @click="emit('back')">← Intervenants</button>

      <div v-if="speaker">
        <!-- Avatar + nom -->
        <div v-if="!editing" class="flex items-center gap-4">
          <div
            class="w-12 h-12 rounded-full flex items-center justify-center text-sm font-bold text-background shrink-0"
            :style="{ backgroundColor: speaker.avatar_color ?? '#6B7280' }"
          >
            {{ initials(speaker.name) }}
          </div>
          <div class="flex-1">
            <h2 class="text-sm font-semibold">{{ speaker.name }}</h2>
            <p class="text-[11px] text-secondary">{{ transcriptions.length }} transcription{{ transcriptions.length !== 1 ? 's' : '' }}</p>
          </div>
          <Button variant="ghost" @click="editing = true">Renommer</Button>
        </div>

        <!-- Formulaire édition -->
        <div v-else class="space-y-2 bg-secondary/5 border border-secondary/20 rounded-xl p-4">
          <input
            v-model="editName"
            type="text"
            class="w-full bg-secondary/10 border border-secondary/20 rounded px-3 py-1.5 text-xs focus:outline-none focus:border-primary/50"
            @keydown.enter="saveEdit"
            @keydown.escape="editing = false"
          />
          <div class="space-y-1">
            <span class="text-[11px] text-secondary">Entité</span>
            <EntityPicker v-model="editEntityId" />
          </div>
          <div class="flex gap-2">
            <Button @click="saveEdit">Enregistrer</Button>
            <Button variant="ghost" @click="editing = false">Annuler</Button>
          </div>
        </div>

        <!-- Transcriptions liées -->
        <div class="mt-4 space-y-2">
          <div class="text-[10px] text-secondary font-semibold uppercase tracking-wider">
            Transcriptions
          </div>
          <div v-if="!transcriptions.length" class="text-xs text-secondary/50 py-4 text-center">
            Aucune transcription liée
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

        <!-- Fusion -->
        <div class="mt-6 pt-4 border-t border-secondary/10">
          <div v-if="!merging" class="flex items-center justify-between">
            <span class="text-[10px] text-secondary font-semibold uppercase tracking-wider">Fusion</span>
            <Button variant="ghost" @click="merging = true; mergeQuery = ''; mergeCandidates = []; mergeTarget = null">
              Fusionner avec…
            </Button>
          </div>

          <div v-else class="space-y-2">
            <p class="text-[11px] text-secondary">
              Choisir l'intervenant à absorber dans <strong>{{ speaker.name }}</strong>. Ses transcriptions seront réassignées et il sera supprimé.
            </p>

            <!-- Recherche -->
            <div class="relative">
              <input
                v-model="mergeQuery"
                type="text"
                placeholder="Rechercher un intervenant…"
                class="w-full bg-secondary/10 border border-secondary/20 rounded px-3 py-1.5 text-xs focus:outline-none focus:border-primary/50"
                @input="onMergeInput"
              />
              <div
                v-if="mergeCandidates.length"
                class="absolute top-full left-0 right-0 mt-1 bg-background border border-secondary/20 rounded-lg shadow-lg z-50 py-1 overflow-hidden"
              >
                <button
                  v-for="s in mergeCandidates"
                  :key="s.id"
                  class="w-full text-left px-3 py-1.5 text-xs hover:bg-secondary/10 flex items-center gap-2"
                  :class="{ 'bg-primary/10 text-primary': mergeTarget?.id === s.id }"
                  @click="mergeTarget = s; mergeQuery = s.name; mergeCandidates = []"
                >
                  <div
                    class="w-5 h-5 rounded-full flex items-center justify-center text-[9px] font-bold text-background shrink-0"
                    :style="{ backgroundColor: s.avatar_color ?? '#6B7280' }"
                  >{{ initials(s.name) }}</div>
                  {{ s.name }}
                </button>
              </div>
            </div>

            <!-- Cible sélectionnée -->
            <div v-if="mergeTarget" class="flex items-center gap-2 text-xs bg-error/5 border border-error/20 rounded px-3 py-2">
              <span class="text-secondary">Absorber</span>
              <strong>{{ mergeTarget.name }}</strong>
              <span class="text-secondary">→</span>
              <strong>{{ speaker.name }}</strong>
            </div>

            <div class="flex gap-2">
              <Button
                :disabled="!mergeTarget"
                class="!bg-error/10 !text-error hover:!bg-error/20 border-error/20!"
                @click="confirmMerge"
              >
                Fusionner
              </Button>
              <Button variant="ghost" @click="merging = false">Annuler</Button>
            </div>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>
