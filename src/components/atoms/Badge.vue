<script setup lang="ts">
defineProps<{
  label: string
  color?: string | null
}>()
</script>

<template>
  <span
    class="inline-flex items-center px-1.5 py-0.5 rounded text-[10px] font-medium"
    :style="color ? { backgroundColor: color + '22', color } : undefined"
    :class="!color ? 'bg-secondary/15 text-secondary' : ''"
  >
    {{ label }}
  </span>
</template>
