<script setup lang="ts">
import Toggle from '../atoms/Toggle.vue'

const props = defineProps<{
  modelValue: boolean
  label: string
  icon: string
  disabled?: boolean
}>()

const emit = defineEmits<{ 'update:modelValue': [value: boolean] }>()
</script>

<template>
  <button
    class="w-full flex items-center justify-between px-2.5 py-1.5 rounded transition-colors"
    :class="props.disabled ? 'opacity-50 cursor-not-allowed' : 'hover:bg-secondary/8'"
    :disabled="props.disabled"
    @click="!props.disabled && emit('update:modelValue', !props.modelValue)"
  >
    <span class="text-[11px] flex items-center gap-1.5">
      <span>{{ icon }}</span>{{ label }}
    </span>
    <Toggle :model-value="modelValue" />
  </button>
</template>
