<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import type { Project } from '../../types/project'

const props = defineProps<{
  modelValue: string | null
}>()

const emit = defineEmits<{
  'update:modelValue': [value: string | null]
}>()

const projects = ref<Project[]>([])
const showCreate = ref(false)
const newName = ref('')

onMounted(async () => {
  await loadProjects()
})

async function loadProjects() {
  try {
    projects.value = await invoke<Project[]>('list_projects')
  } catch {}
}

async function handleCreate() {
  const name = newName.value.trim()
  if (!name) return
  try {
    const p = await invoke<Project>('create_project', { name })
    await loadProjects()
    emit('update:modelValue', p.id)
    showCreate.value = false
    newName.value = ''
  } catch (e) {
    console.error('Erreur création projet:', e)
  }
}
</script>

<template>
  <div class="space-y-1">
    <div class="flex gap-2 items-center">
      <select
        :value="modelValue ?? ''"
        class="flex-1 bg-secondary/10 border border-secondary/20 rounded px-2 py-1 text-xs focus:outline-none focus:border-primary/50"
        @change="emit('update:modelValue', ($event.target as HTMLSelectElement).value || null)"
      >
        <option value="">Aucun projet</option>
        <option v-for="p in projects" :key="p.id" :value="p.id">{{ p.name }}</option>
      </select>
      <button
        class="text-xs text-secondary hover:text-text px-1.5"
        title="Nouveau projet"
        @click="showCreate = !showCreate"
      >+</button>
    </div>
    <div v-if="showCreate" class="flex gap-1">
      <input
        v-model="newName"
        type="text"
        placeholder="Nom du projet…"
        class="flex-1 bg-secondary/10 border border-secondary/20 rounded px-2 py-1 text-xs focus:outline-none focus:border-primary/50 placeholder-secondary/40"
        @keydown.enter="handleCreate"
        @keydown.escape="showCreate = false"
      />
      <button
        class="bg-primary text-background text-xs px-2 py-1 rounded hover:opacity-90"
        @click="handleCreate"
      >OK</button>
    </div>
  </div>
</template>
