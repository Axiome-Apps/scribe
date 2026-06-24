<script setup lang="ts">
defineProps<{ status: 'idle' | 'recording' | 'transcribing' }>()

const labels = { idle: 'Prêt', recording: 'Enregistrement…', transcribing: 'Transcription…' }
</script>

<template>
  <span
    class="text-[11px] px-2 py-0.5 rounded-full font-medium"
    :class="{
      'bg-secondary/15 text-secondary': status === 'idle',
      'bg-error/15 text-error': status === 'recording',
      'bg-warning/15 text-warning': status === 'transcribing',
    }"
  >{{ labels[status] }}</span>
</template>
