<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import Button from '../atoms/Button.vue'
import Badge from '../atoms/Badge.vue'
import EntityPicker from '../molecules/EntityPicker.vue'
import type { Project } from '../../types/project'

const emit = defineEmits<{
  openProject: [id: string]
}>()

const projects = ref<Project[]>([])
const showCreate = ref(false)
const form = ref({ name: '', description: '', color: '', entityId: null as string | null })

const COLORS = ['#7C3AED', '#2563EB', '#059669', '#D97706', '#DC2626', '#DB2777']

onMounted(loadProjects)

async function loadProjects() {
  try {
    projects.value = await invoke<Project[]>('list_projects')
  } catch {}
}

async function handleCreate() {
  const name = form.value.name.trim()
  if (!name) return
  try {
    await invoke('create_project', {
      name,
      description: form.value.description.trim() || null,
      color: form.value.color || null,
      entityId: form.value.entityId,
    })
    form.value = { name: '', description: '', color: '', entityId: null }
    showCreate.value = false
    await loadProjects()
  } catch (e) {
    console.error('Erreur création projet:', e)
  }
}

async function handleDelete(id: string) {
  if (!confirm('Supprimer ce projet ? Les transcriptions ne seront pas supprimées.')) return
  try {
    await invoke('delete_project', { id })
    await loadProjects()
  } catch {}
}
</script>

<template>
  <div class="flex-1 overflow-y-auto">
    <div class="max-w-lg mx-auto px-6 py-6 space-y-4">
      <div class="flex items-center justify-between">
        <h2 class="text-sm font-semibold">Projets</h2>
        <Button variant="ghost" @click="showCreate = !showCreate">+ Nouveau</Button>
      </div>

      <!-- Formulaire création -->
      <div v-if="showCreate" class="bg-secondary/5 border border-secondary/20 rounded-xl p-4 space-y-3">
        <input
          v-model="form.name"
          type="text"
          placeholder="Nom du projet"
          class="w-full bg-secondary/10 border border-secondary/20 rounded px-3 py-1.5 text-xs focus:outline-none focus:border-primary/50"
          @keydown.enter="handleCreate"
        />
        <input
          v-model="form.description"
          type="text"
          placeholder="Description (optionnel)"
          class="w-full bg-secondary/10 border border-secondary/20 rounded px-3 py-1.5 text-xs focus:outline-none focus:border-primary/50"
        />
        <div class="space-y-1">
          <span class="text-[11px] text-secondary">Entité</span>
          <EntityPicker v-model="form.entityId" />
        </div>
        <div class="flex items-center gap-2">
          <span class="text-[11px] text-secondary">Couleur :</span>
          <button
            v-for="c in COLORS"
            :key="c"
            class="w-4 h-4 rounded-full transition-transform hover:scale-110"
            :style="{ backgroundColor: c, boxShadow: form.color === c ? `0 0 0 2px var(--color-background), 0 0 0 4px ${c}` : 'none' }"
            @click="form.color = form.color === c ? '' : c"
          />
        </div>
        <div class="flex gap-2">
          <Button @click="handleCreate">Créer</Button>
          <Button variant="ghost" @click="showCreate = false">Annuler</Button>
        </div>
      </div>

      <!-- Liste des projets -->
      <div v-if="!projects.length" class="text-xs text-secondary/50 text-center py-8">
        Aucun projet
      </div>
      <div class="space-y-1.5">
        <div
          v-for="p in projects"
          :key="p.id"
          class="flex items-center gap-3 px-3 py-2.5 rounded-xl hover:bg-secondary/5 cursor-pointer group"
          @click="emit('openProject', p.id)"
        >
          <div
            class="w-2.5 h-2.5 rounded-full shrink-0"
            :style="p.color ? { backgroundColor: p.color } : { backgroundColor: 'var(--color-secondary)' }"
          />
          <div class="flex-1 min-w-0">
            <div class="text-xs font-medium truncate">{{ p.name }}</div>
            <div v-if="p.description" class="text-[11px] text-secondary truncate">{{ p.description }}</div>
          </div>
          <button
            class="text-secondary/30 hover:text-error text-xs opacity-0 group-hover:opacity-100 transition-opacity"
            @click.stop="handleDelete(p.id)"
          >✕</button>
        </div>
      </div>
    </div>
  </div>
</template>
