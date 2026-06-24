<script setup lang="ts">
import Spinner from '../atoms/Spinner.vue'
import Button from '../atoms/Button.vue'

defineProps<{ title: string; error: string | null }>()
defineEmits<{ back: [] }>()
</script>

<template>
  <div class="flex-1 flex flex-col items-center justify-center gap-5 px-8">
    <Spinner v-if="!error" />
    <div v-else class="w-8 h-8 rounded-full bg-error/15 flex items-center justify-center text-error font-bold text-sm">
      ✕
    </div>

    <p class="text-sm font-medium text-center">
      {{ error ? 'Erreur de transcription' : title }}
    </p>

    <div v-if="!error" class="w-56 h-2 bg-secondary/15 rounded-full overflow-hidden">
      <div class="h-full w-1/3 bg-primary rounded-full progress-bar" />
    </div>

    <div v-if="error" class="bg-error/8 border border-error/20 rounded-lg px-4 py-3 text-[11px] text-error font-mono leading-relaxed max-w-md text-center">
      {{ error }}
    </div>

    <Button v-if="error" variant="ghost" @click="$emit('back')">← Retour</Button>
  </div>
</template>

<style scoped>
@keyframes progress-slide {
  0%   { transform: translateX(-100%); }
  100% { transform: translateX(400%); }
}
.progress-bar { animation: progress-slide 1.4s ease-in-out infinite; }
</style>
