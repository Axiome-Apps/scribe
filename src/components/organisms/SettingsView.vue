<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import Button from '../atoms/Button.vue'
import type { Speaker } from '../../types/speaker'

interface Settings {
  hf_token?: string
  default_model?: string
  default_language?: string
  self_speaker_id?: string | null
}

const settings = defineModel<Settings>({ required: true })

defineEmits<{ save: []; cancel: [] }>()

const speakers = ref<Speaker[]>([])

onMounted(async () => {
  try {
    speakers.value = await invoke<Speaker[]>('list_global_speakers')
  } catch {}
})
</script>

<template>
  <div class="flex-1 overflow-y-auto">
    <div class="max-w-md mx-auto px-6 py-8 space-y-5">
      <h2 class="text-sm font-semibold">Paramètres</h2>

      <div class="space-y-4">
        <label class="block space-y-1">
          <span class="text-xs font-medium text-secondary">HF Token (Hugging Face)</span>
          <input
            v-model="settings.hf_token"
            type="password"
            placeholder="hf_..."
            class="w-full bg-secondary/10 border border-secondary/20 rounded px-3 py-1.5 text-xs focus:outline-none focus:border-primary/50"
          />
        </label>

        <label class="block space-y-1">
          <span class="text-xs font-medium text-secondary">Modèle par défaut</span>
          <select
            v-model="settings.default_model"
            class="w-full bg-secondary/10 border border-secondary/20 rounded px-3 py-1.5 text-xs focus:outline-none focus:border-primary/50"
          >
            <option value="large-v3">large-v3 (meilleure qualité)</option>
            <option value="medium">medium</option>
            <option value="small">small (rapide)</option>
            <option value="base">base (très rapide)</option>
          </select>
        </label>

        <label class="block space-y-1">
          <span class="text-xs font-medium text-secondary">Langue par défaut</span>
          <select
            v-model="settings.default_language"
            class="w-full bg-secondary/10 border border-secondary/20 rounded px-3 py-1.5 text-xs focus:outline-none focus:border-primary/50"
          >
            <option value="fr">Français</option>
            <option value="en">Anglais</option>
            <option value="auto">Auto-détection</option>
          </select>
        </label>

        <div class="space-y-1">
          <span class="text-xs font-medium text-secondary">Moi (intervenant par défaut)</span>
          <p class="text-[11px] text-secondary/60">Affiché "Moi" dans les transcriptions.</p>
          <select
            :value="settings.self_speaker_id ?? ''"
            class="w-full bg-secondary/10 border border-secondary/20 rounded px-3 py-1.5 text-xs focus:outline-none focus:border-primary/50"
            @change="settings.self_speaker_id = ($event.target as HTMLSelectElement).value || null"
          >
            <option value="">— Aucun —</option>
            <option v-for="s in speakers" :key="s.id" :value="s.id">{{ s.name }}</option>
          </select>
          <p v-if="!speakers.length" class="text-[11px] text-secondary/50">
            Créez d'abord un intervenant dans la section "Intervenants".
          </p>
        </div>
      </div>

      <div class="flex gap-2 pt-1">
        <Button @click="$emit('save')">Enregistrer</Button>
        <Button variant="ghost" @click="$emit('cancel')">Annuler</Button>
      </div>
    </div>
  </div>
</template>
