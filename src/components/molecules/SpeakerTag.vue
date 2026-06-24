<script setup lang="ts">
defineProps<{ speakerId: string; name: string | null }>()
defineEmits<{ update: [id: string, name: string] }>()
</script>

<template>
  <div class="flex items-center gap-1.5 bg-secondary/10 rounded-lg px-2.5 py-1">
    <span class="text-[11px] text-secondary font-mono">{{ speakerId }}</span>
    <span class="text-secondary/40 text-xs">→</span>
    <input
      :value="name ?? ''"
      type="text"
      placeholder="Nom…"
      class="bg-transparent border-none outline-none text-xs text-text w-24 placeholder-secondary/40"
      @blur="$emit('update', speakerId, ($event.target as HTMLInputElement).value)"
      @keydown.enter="($event.target as HTMLInputElement).blur()"
    />
  </div>
</template>
