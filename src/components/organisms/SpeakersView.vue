<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import Button from '../atoms/Button.vue'
import EntityPicker from '../molecules/EntityPicker.vue'
import type { Speaker } from '../../types/speaker'

const emit = defineEmits<{
  openSpeaker: [id: string]
}>()

const speakers = ref<Speaker[]>([])
const showCreate = ref(false)
const newName = ref('')
const newEntityId = ref<string | null>(null)

const AVATAR_COLORS = ['#7C3AED', '#2563EB', '#059669', '#D97706', '#DC2626', '#DB2777']

onMounted(loadSpeakers)

async function loadSpeakers() {
  try {
    speakers.value = await invoke<Speaker[]>('list_global_speakers')
  } catch {}
}

async function handleCreate() {
  const name = newName.value.trim()
  if (!name) return
  try {
    await invoke('create_global_speaker', {
      name,
      avatarColor: AVATAR_COLORS[speakers.value.length % AVATAR_COLORS.length],
      entityId: newEntityId.value,
    })
    newName.value = ''
    newEntityId.value = null
    showCreate.value = false
    await loadSpeakers()
  } catch {}
}

async function handleDelete(id: string) {
  if (!confirm('Supprimer cet intervenant ?')) return
  try {
    await invoke('delete_global_speaker', { id })
    await loadSpeakers()
  } catch {}
}

function initials(name: string): string {
  return name.split(' ').map(w => w[0]).join('').toUpperCase().slice(0, 2)
}
</script>

<template>
  <div class="flex-1 overflow-y-auto">
    <div class="max-w-lg mx-auto px-6 py-6 space-y-4">
      <div class="flex items-center justify-between">
        <h2 class="text-sm font-semibold">Intervenants</h2>
        <Button variant="ghost" @click="showCreate = !showCreate">+ Nouveau</Button>
      </div>

      <!-- Formulaire création -->
      <div v-if="showCreate" class="space-y-2 bg-secondary/5 border border-secondary/20 rounded-xl p-3">
        <input
          v-model="newName"
          type="text"
          placeholder="Nom de l'intervenant…"
          class="w-full bg-secondary/10 border border-secondary/20 rounded px-3 py-1.5 text-xs focus:outline-none focus:border-primary/50"
          @keydown.enter="handleCreate"
          @keydown.escape="showCreate = false"
        />
        <EntityPicker v-model="newEntityId" />
        <div class="flex gap-2">
          <Button @click="handleCreate">Créer</Button>
          <Button variant="ghost" @click="showCreate = false">Annuler</Button>
        </div>
      </div>

      <!-- Liste des speakers -->
      <div v-if="!speakers.length" class="text-xs text-secondary/50 text-center py-8">
        Aucun intervenant
      </div>
      <div class="space-y-1.5">
        <div
          v-for="s in speakers"
          :key="s.id"
          class="flex items-center gap-3 px-3 py-2.5 rounded-xl hover:bg-secondary/5 cursor-pointer group"
          @click="emit('openSpeaker', s.id)"
        >
          <div
            class="w-7 h-7 rounded-full flex items-center justify-center text-[10px] font-bold text-background shrink-0"
            :style="{ backgroundColor: s.avatar_color ?? '#6B7280' }"
          >
            {{ initials(s.name) }}
          </div>
          <span class="flex-1 text-xs font-medium truncate">{{ s.name }}</span>
          <button
            class="text-secondary/30 hover:text-error text-xs opacity-0 group-hover:opacity-100 transition-opacity"
            @click.stop="handleDelete(s.id)"
          >✕</button>
        </div>
      </div>
    </div>
  </div>
</template>
