<script setup lang="ts">
import ProjectPicker from './ProjectPicker.vue'

const model = defineModel<string>('model', { default: 'large-v3' })
const language = defineModel<string>('language', { default: 'fr' })
const speakers = defineModel<number | null>('speakers', { default: null })
const projectId = defineModel<string | null>('projectId', { default: null })

defineEmits<{ submit: [] }>()
</script>

<template>
  <div class="space-y-2 pt-1">
    <div class="flex gap-2">
      <select v-model="model" class="flex-1 bg-secondary/10 border border-secondary/20 rounded px-2 py-1 text-xs focus:outline-none focus:border-primary/50">
        <option value="large-v3">large-v3</option>
        <option value="medium">medium</option>
        <option value="small">small</option>
        <option value="base">base</option>
      </select>
      <select v-model="language" class="w-14 bg-secondary/10 border border-secondary/20 rounded px-2 py-1 text-xs focus:outline-none focus:border-primary/50">
        <option value="fr">fr</option>
        <option value="en">en</option>
        <option value="auto">auto</option>
      </select>
    </div>
    <ProjectPicker v-model="projectId" />
    <div class="flex gap-2">
      <input
        v-model.number="speakers"
        type="number" min="1" max="10" placeholder="Nb speakers"
        class="flex-1 bg-secondary/10 border border-secondary/20 rounded px-2 py-1 text-xs focus:outline-none focus:border-primary/50 placeholder-secondary/40"
      />
      <button
        class="bg-primary text-background text-xs font-medium px-3 py-1 rounded hover:opacity-90"
        @click="$emit('submit')"
      >
        Transcrire
      </button>
    </div>
  </div>
</template>
