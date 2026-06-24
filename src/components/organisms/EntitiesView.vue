<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import Button from '../atoms/Button.vue'
import type { Entity } from '../../types/entity'

const emit = defineEmits<{ openEntity: [id: string] }>()

const entities = ref<Entity[]>([])
const showCreate = ref(false)
const form = ref({ name: '', description: '', color: '' })

const COLORS = ['#7C3AED', '#2563EB', '#059669', '#D97706', '#DC2626', '#DB2777']

onMounted(load)

async function load() {
  try { entities.value = await invoke<Entity[]>('list_entities') } catch {}
}

async function handleCreate() {
  const name = form.value.name.trim()
  if (!name) return
  try {
    await invoke('create_entity', {
      name,
      description: form.value.description.trim() || null,
      color: form.value.color || null,
    })
    form.value = { name: '', description: '', color: '' }
    showCreate.value = false
    await load()
  } catch {}
}

async function handleDelete(id: string) {
  if (!confirm('Supprimer cette entité ? Les projets et intervenants liés ne seront pas supprimés.')) return
  try { await invoke('delete_entity', { id }); await load() } catch {}
}
</script>

<template>
  <div class="flex-1 overflow-y-auto">
    <div class="max-w-lg mx-auto px-6 py-6 space-y-4">
      <div class="flex items-center justify-between">
        <h2 class="text-sm font-semibold">Entités</h2>
        <Button variant="ghost" @click="showCreate = !showCreate">+ Nouveau</Button>
      </div>

      <div v-if="showCreate" class="bg-secondary/5 border border-secondary/20 rounded-xl p-4 space-y-3">
        <input v-model="form.name" type="text" placeholder="Nom de l'entité"
          class="w-full bg-secondary/10 border border-secondary/20 rounded px-3 py-1.5 text-xs focus:outline-none focus:border-primary/50"
          @keydown.enter="handleCreate" />
        <input v-model="form.description" type="text" placeholder="Description (optionnel)"
          class="w-full bg-secondary/10 border border-secondary/20 rounded px-3 py-1.5 text-xs focus:outline-none focus:border-primary/50" />
        <div class="flex items-center gap-2">
          <span class="text-[11px] text-secondary">Couleur :</span>
          <button v-for="c in COLORS" :key="c"
            class="w-4 h-4 rounded-full transition-transform hover:scale-110"
            :style="{ backgroundColor: c, boxShadow: form.color === c ? `0 0 0 2px var(--color-background), 0 0 0 4px ${c}` : 'none' }"
            @click="form.color = form.color === c ? '' : c" />
        </div>
        <div class="flex gap-2">
          <Button @click="handleCreate">Créer</Button>
          <Button variant="ghost" @click="showCreate = false">Annuler</Button>
        </div>
      </div>

      <div v-if="!entities.length" class="text-xs text-secondary/50 text-center py-8">Aucune entité</div>
      <div class="space-y-1.5">
        <div v-for="e in entities" :key="e.id"
          class="flex items-center gap-3 px-3 py-2.5 rounded-xl hover:bg-secondary/5 cursor-pointer group"
          @click="emit('openEntity', e.id)">
          <div class="w-2.5 h-2.5 rounded-full shrink-0"
            :style="e.color ? { backgroundColor: e.color } : { backgroundColor: 'var(--color-secondary)' }" />
          <div class="flex-1 min-w-0">
            <div class="text-xs font-medium truncate">{{ e.name }}</div>
            <div v-if="e.description" class="text-[11px] text-secondary truncate">{{ e.description }}</div>
          </div>
          <button class="text-secondary/30 hover:text-error text-xs opacity-0 group-hover:opacity-100 transition-opacity"
            @click.stop="handleDelete(e.id)">✕</button>
        </div>
      </div>
    </div>
  </div>
</template>
