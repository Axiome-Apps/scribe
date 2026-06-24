<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import type { Entity } from '../../types/entity'

const props = defineProps<{ modelValue: string | null }>()
const emit = defineEmits<{ 'update:modelValue': [value: string | null] }>()

const entities = ref<Entity[]>([])
const showCreate = ref(false)
const newName = ref('')

onMounted(async () => {
  try {
    entities.value = await invoke<Entity[]>('list_entities')
  } catch {}
})

async function handleCreate() {
  const name = newName.value.trim()
  if (!name) return
  try {
    const e = await invoke<Entity>('create_entity', { name })
    entities.value.push(e)
    entities.value.sort((a, b) => a.name.localeCompare(b.name))
    emit('update:modelValue', e.id)
    showCreate.value = false
    newName.value = ''
  } catch {}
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
        <option value="">Aucune entité</option>
        <option v-for="e in entities" :key="e.id" :value="e.id">{{ e.name }}</option>
      </select>
      <button class="text-xs text-secondary hover:text-text px-1.5" title="Nouvelle entité" @click="showCreate = !showCreate">+</button>
    </div>
    <div v-if="showCreate" class="flex gap-1">
      <input
        v-model="newName"
        type="text"
        placeholder="Nom de l'entité…"
        class="flex-1 bg-secondary/10 border border-secondary/20 rounded px-2 py-1 text-xs focus:outline-none focus:border-primary/50 placeholder-secondary/40"
        @keydown.enter="handleCreate"
        @keydown.escape="showCreate = false"
      />
      <button class="bg-primary text-background text-xs px-2 py-1 rounded hover:opacity-90" @click="handleCreate">OK</button>
    </div>
  </div>
</template>
