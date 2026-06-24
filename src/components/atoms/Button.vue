<script setup lang="ts">
withDefaults(defineProps<{
  variant?: 'primary' | 'error' | 'ghost'
  disabled?: boolean
  full?: boolean
}>(), { variant: 'primary', disabled: false, full: false })
</script>

<template>
  <button
    :disabled="disabled"
    class="text-xs font-medium py-1.5 px-3 rounded transition-opacity"
    :class="[
      full ? 'w-full' : '',
      variant === 'primary' && !disabled && 'bg-primary text-background hover:opacity-90 active:opacity-80',
      variant === 'primary' && disabled  && 'bg-primary/30 text-primary/50 cursor-not-allowed',
      variant === 'error'   && !disabled && 'bg-error text-background hover:opacity-90 active:opacity-80',
      variant === 'error'   && disabled  && 'bg-error/20 text-error/40 cursor-not-allowed',
      variant === 'ghost'   && !disabled && 'text-secondary hover:text-text hover:bg-secondary/10',
      variant === 'ghost'   && disabled  && 'text-secondary/40 cursor-not-allowed',
    ]"
  >
    <slot />
  </button>
</template>
