<script setup lang="ts">
defineProps<{ modelValue: boolean; disabled?: boolean }>()
defineEmits<{ 'update:modelValue': [value: boolean] }>()
</script>

<template>
  <span
    class="relative inline-flex w-8 h-4 rounded-full transition-colors duration-200 shrink-0"
    :class="modelValue ? 'bg-primary' : 'bg-secondary/25'"
  >
    <span
      class="absolute top-0.5 left-0.5 w-3 h-3 bg-background rounded-full shadow-sm transition-transform duration-200"
      :class="modelValue ? 'translate-x-4' : 'translate-x-0'"
    />
  </span>
</template>
