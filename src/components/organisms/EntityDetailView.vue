<script setup lang="ts">
import { ref, onMounted, watch } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import Button from '../atoms/Button.vue'
import type { Entity } from '../../types/entity'
import type { Project } from '../../types/project'
import type { Speaker } from '../../types/speaker'

const props = defineProps<{ entityId: string }>()
const emit = defineEmits<{
  back: []
  openProject: [id: string]
  openSpeaker: [id: string]
}>()

const entity = ref<Entity | null>(null)
const projects = ref<Project[]>([])
const speakers = ref<Speaker[]>([])
const editing = ref(false)
const form = ref({ name: '', description: '', color: '' })

const COLORS = ['#7C3AED', '#2563EB', '#059669', '#D97706', '#DC2626', '#DB2777']

onMounted(load)
watch(() => props.entityId, load)

async function load() {
  try {
    entity.value = await invoke<Entity>('get_entity', { id: props.entityId })
    projects.value = await invoke<Project[]>('list_projects_by_entity', { entityId: props.entityId })
    speakers.value = await invoke<Speaker[]>('list_speakers_by_entity', { entityId: props.entityId })
    if (entity.value) {
      form.value = { name: entity.value.name, description: entity.value.description ?? '', color: entity.value.color ?? '' }
    }
  } catch {}
}

async function saveEdit() {
  if (!form.value.name.trim()) return
  try {
    entity.value = await invoke<Entity>('update_entity', {
      id: props.entityId,
      name: form.value.name.trim(),
      description: form.value.description.trim() || null,
      color: form.value.color || null,
    })
    editing.value = false
  } catch {}
}

function initials(name: string) {
  return name.split(' ').map(w => w[0]).join('').toUpperCase().slice(0, 2)
}
</script>

<template>
  <div class="flex-1 overflow-y-auto">
    <div class="max-w-lg mx-auto px-6 py-6 space-y-5">
      <button class="text-secondary hover:text-text text-xs" @click="emit('back')">← Entités</button>

      <div v-if="entity">
        <!-- Header entité -->
        <div v-if="!editing" class="flex items-center gap-3">
          <div class="w-3 h-3 rounded-full shrink-0"
            :style="entity.color ? { backgroundColor: entity.color } : { backgroundColor: 'var(--color-secondary)' }" />
          <div class="flex-1">
            <h2 class="text-sm font-semibold">{{ entity.name }}</h2>
            <p v-if="entity.description" class="text-[11px] text-secondary">{{ entity.description }}</p>
          </div>
          <Button variant="ghost" @click="editing = true">Modifier</Button>
        </div>

        <div v-else class="space-y-2 bg-secondary/5 border border-secondary/20 rounded-xl p-4">
          <input v-model="form.name" type="text"
            class="w-full bg-secondary/10 border border-secondary/20 rounded px-3 py-1.5 text-xs focus:outline-none focus:border-primary/50" />
          <input v-model="form.description" type="text" placeholder="Description"
            class="w-full bg-secondary/10 border border-secondary/20 rounded px-3 py-1.5 text-xs focus:outline-none focus:border-primary/50" />
          <div class="flex items-center gap-2">
            <button v-for="c in COLORS" :key="c"
              class="w-4 h-4 rounded-full transition-transform hover:scale-110"
              :style="{ backgroundColor: c, boxShadow: form.color === c ? `0 0 0 2px var(--color-background), 0 0 0 4px ${c}` : 'none' }"
              @click="form.color = form.color === c ? '' : c" />
          </div>
          <div class="flex gap-2">
            <Button @click="saveEdit">Enregistrer</Button>
            <Button variant="ghost" @click="editing = false">Annuler</Button>
          </div>
        </div>

        <!-- Projets liés -->
        <div class="mt-5 space-y-2">
          <div class="text-[10px] text-secondary font-semibold uppercase tracking-wider">
            Projets ({{ projects.length }})
          </div>
          <div v-if="!projects.length" class="text-xs text-secondary/50 py-2">Aucun projet lié</div>
          <button v-for="p in projects" :key="p.id"
            class="w-full text-left flex items-center gap-2.5 px-3 py-2 rounded-xl hover:bg-secondary/5 transition-colors"
            @click="emit('openProject', p.id)">
            <div class="w-2 h-2 rounded-full shrink-0"
              :style="p.color ? { backgroundColor: p.color } : { backgroundColor: 'var(--color-secondary)' }" />
            <span class="text-xs truncate">{{ p.name }}</span>
          </button>
        </div>

        <!-- Intervenants liés -->
        <div class="mt-5 space-y-2">
          <div class="text-[10px] text-secondary font-semibold uppercase tracking-wider">
            Intervenants ({{ speakers.length }})
          </div>
          <div v-if="!speakers.length" class="text-xs text-secondary/50 py-2">Aucun intervenant lié</div>
          <button v-for="s in speakers" :key="s.id"
            class="w-full text-left flex items-center gap-2.5 px-3 py-2 rounded-xl hover:bg-secondary/5 transition-colors"
            @click="emit('openSpeaker', s.id)">
            <div class="w-6 h-6 rounded-full flex items-center justify-center text-[9px] font-bold text-background shrink-0"
              :style="{ backgroundColor: s.avatar_color ?? '#6B7280' }">
              {{ initials(s.name) }}
            </div>
            <span class="text-xs truncate">{{ s.name }}</span>
          </button>
        </div>
      </div>
    </div>
  </div>
</template>
