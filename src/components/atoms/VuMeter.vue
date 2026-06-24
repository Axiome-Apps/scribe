<script setup lang="ts">
defineProps<{ level: number; silenceHint?: boolean }>()
</script>

<template>
  <div class="space-y-1">
    <div class="h-1 bg-secondary/15 rounded-full overflow-hidden">
      <div
        class="h-full rounded-full transition-all duration-75"
        :class="level > 0.15 ? 'bg-error' : level > 0.05 ? 'bg-warning' : 'bg-primary'"
        :style="{ width: `${Math.min(100, level * 600)}%` }"
      />
    </div>
    <p v-if="silenceHint && level < 0.001" class="text-[10px] text-secondary/50 text-center">
      Silence — vérifier les permissions Screen Recording
    </p>
  </div>
</template>
