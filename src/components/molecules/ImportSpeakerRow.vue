<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import type { Speaker } from '../../types/speaker'

export type SpeakerAction = 'create' | 'link' | 'skip'

export interface SpeakerImportState {
  label: string
  proposedName: string
  action: SpeakerAction
  linkedSpeakerId: string | null
  existingMatch: Speaker | null
}

const props = defineProps<{ state: SpeakerImportState }>()
const emit = defineEmits<{ update: [state: SpeakerImportState] }>()

const allSpeakers = ref<Speaker[]>([])

onMounted(async () => {
  try {
    allSpeakers.value = await invoke<Speaker[]>('list_global_speakers')
  } catch {}
})

function patch(partial: Partial<SpeakerImportState>) {
  emit('update', { ...props.state, ...partial })
}

function onActionChange(action: SpeakerAction) {
  if (action === 'link') {
    const match = props.state.existingMatch ?? allSpeakers.value[0] ?? null
    patch({ action, linkedSpeakerId: match?.id ?? null })
  } else {
    patch({ action, linkedSpeakerId: null })
  }
}
</script>

<template>
  <div class="grid grid-cols-[1fr_auto_1fr] items-center gap-3 py-2.5 border-b border-secondary/10 last:border-0">

    <!-- Nom trouvé dans le fichier -->
    <span class="text-xs text-text truncate" :title="state.label">
      {{ state.label }}
    </span>

    <!-- Actions -->
    <div class="flex gap-1 shrink-0">
      <button
        v-for="opt in (['create', 'link', 'skip'] as SpeakerAction[])"
        :key="opt"
        class="px-2 py-1 rounded text-[11px] border transition-colors"
        :class="state.action === opt
          ? 'bg-primary text-background border-primary'
          : 'border-secondary/20 text-secondary hover:border-secondary/40 hover:text-text'"
        @click="onActionChange(opt)"
      >
        {{ opt === 'create' ? 'Créer' : opt === 'link' ? 'Lier' : 'Ignorer' }}
      </button>
    </div>

    <!-- Valeur à droite -->
    <div class="min-w-0">
      <input
        v-if="state.action === 'create'"
        :value="state.proposedName"
        type="text"
        class="w-full bg-secondary/10 border border-secondary/20 rounded px-2.5 py-1 text-xs focus:outline-none focus:border-primary/50"
        @input="patch({ proposedName: ($event.target as HTMLInputElement).value })"
      />
      <select
        v-else-if="state.action === 'link'"
        :value="state.linkedSpeakerId ?? ''"
        class="w-full bg-secondary/10 border border-secondary/20 rounded px-2.5 py-1 text-xs focus:outline-none focus:border-primary/50 appearance-none"
        @change="patch({ linkedSpeakerId: ($event.target as HTMLSelectElement).value || null })"
      >
        <option value="">— Choisir —</option>
        <option v-for="s in allSpeakers" :key="s.id" :value="s.id">{{ s.name }}</option>
      </select>
      <span v-else class="text-[11px] text-secondary/40 italic">non enregistré</span>
    </div>

  </div>
</template>
