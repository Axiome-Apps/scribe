<script setup lang="ts">
import { ref, watch } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import type { Speaker } from '../../types/speaker'

const props = defineProps<{
  label: string
  speakerId: string | null
  speakerName: string | null
  selfSpeakerId?: string | null
  entityColor?: string | null
}>()

const emit = defineEmits<{
  link: [label: string, speakerId: string | null]
}>()

const inputValue = ref(props.speakerName ?? '')
const suggestions = ref<Speaker[]>([])
const isOpen = ref(false)
let searchTimeout: ReturnType<typeof setTimeout> | null = null

watch(() => props.speakerName, val => {
  inputValue.value = val ?? ''
})

async function onInput(e: Event) {
  const q = (e.target as HTMLInputElement).value
  inputValue.value = q
  if (searchTimeout) clearTimeout(searchTimeout)
  if (!q.trim()) {
    suggestions.value = []
    isOpen.value = false
    return
  }
  searchTimeout = setTimeout(async () => {
    try {
      const results = await invoke<Speaker[]>('search_global_speakers', { query: q })
      // Remonter "Moi" en tête
      if (props.selfSpeakerId) {
        const selfIdx = results.findIndex(s => s.id === props.selfSpeakerId)
        if (selfIdx > 0) results.unshift(...results.splice(selfIdx, 1))
      }
      suggestions.value = results
      isOpen.value = true
    } catch {}
  }, 150)
}

function select(speaker: Speaker) {
  inputValue.value = speaker.name
  isOpen.value = false
  emit('link', props.label, speaker.id)
}

async function createAndLink() {
  const name = inputValue.value.trim()
  if (!name) return
  try {
    const speaker = await invoke<Speaker>('create_global_speaker', { name })
    inputValue.value = speaker.name
    isOpen.value = false
    emit('link', props.label, speaker.id)
  } catch (e) {
    console.error('Erreur création speaker:', e)
  }
}

function onBlur() {
  setTimeout(() => { isOpen.value = false }, 150)
}

function unlink() {
  inputValue.value = ''
  emit('link', props.label, null)
}
</script>

<template>
  <div class="relative flex items-center gap-1.5 bg-secondary/10 rounded-lg px-2.5 py-1">
    <span
      class="text-[11px] font-mono shrink-0"
      :style="entityColor ? { color: entityColor } : {}"
      :class="{ 'text-secondary': !entityColor }"
    >{{ label }}</span>
    <span class="text-secondary/40 text-xs shrink-0">→</span>
    <div class="relative flex-1">
      <input
        :value="inputValue"
        type="text"
        placeholder="Nom…"
        class="bg-transparent border-none outline-none text-xs text-text w-full placeholder-secondary/40"
        @input="onInput"
        @blur="onBlur"
        @keydown.escape="isOpen = false"
      />
      <!-- Dropdown suggestions -->
      <div
        v-if="isOpen && (suggestions.length > 0 || inputValue.trim())"
        class="absolute top-full left-0 mt-1 w-48 bg-background border border-secondary/20 rounded-lg shadow-lg z-50 py-1 overflow-hidden"
      >
        <button
          v-for="s in suggestions"
          :key="s.id"
          class="w-full text-left px-3 py-1.5 text-xs hover:bg-secondary/10 flex items-center gap-2"
          @mousedown.prevent="select(s)"
        >
          <span class="truncate">{{ s.name }}</span>
          <span v-if="s.id === selfSpeakerId" class="text-[10px] text-primary bg-primary/10 px-1 rounded shrink-0">Moi</span>
        </button>
        <button
          v-if="inputValue.trim() && !suggestions.some(s => s.name.toLowerCase() === inputValue.toLowerCase())"
          class="w-full text-left px-3 py-1.5 text-xs text-primary hover:bg-primary/10"
          @mousedown.prevent="createAndLink"
        >
          + Créer "{{ inputValue.trim() }}"
        </button>
      </div>
    </div>
    <button
      v-if="speakerId"
      class="text-secondary/40 hover:text-secondary text-xs shrink-0"
      title="Délier"
      @click="unlink"
    >×</button>
  </div>
</template>
