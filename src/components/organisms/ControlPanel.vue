<script setup lang="ts">
import Button from '../atoms/Button.vue'
import VuMeter from '../atoms/VuMeter.vue'
import SourceToggle from '../molecules/SourceToggle.vue'
import TranscribeForm from '../molecules/TranscribeForm.vue'

type Status = 'idle' | 'recording' | 'transcribing'

const props = defineProps<{
  status: Status
  audioLevel: number
  isMonitoring: boolean
  srcSystem: boolean
  srcMic: boolean
  showTranscribeOptions: boolean
  selModel: string
  selLang: string
  selSpeakers: number | null
  selProjectId: string | null
}>()

const emit = defineEmits<{
  record: []
  toggleMonitor: []
  'update:srcSystem': [v: boolean]
  'update:srcMic': [v: boolean]
  'update:selModel': [v: string]
  'update:selLang': [v: string]
  'update:selSpeakers': [v: number | null]
  'update:selProjectId': [v: string | null]
  transcribe: []
}>()
</script>

<template>
  <div class="p-3 border-b border-secondary/20 space-y-2.5">
    <!-- Bouton enregistrement -->
    <Button
      :variant="status === 'recording' ? 'error' : 'primary'"
      :disabled="status === 'transcribing'"
      full
      @click="emit('record')"
    >
      {{ status === 'recording' ? 'Arrêter' : 'Démarrer' }}
    </Button>

    <!-- Sources audio -->
    <div class="space-y-1">
      <SourceToggle
        :model-value="srcSystem"
        label="Système"
        icon="🖥"
        :disabled="status === 'recording'"
        @update:model-value="emit('update:srcSystem', $event)"
      />
      <SourceToggle
        :model-value="srcMic"
        label="Micro"
        icon="🎙"
        :disabled="status === 'recording'"
        @update:model-value="emit('update:srcMic', $event)"
      />
    </div>

    <!-- Vuemètre -->
    <VuMeter
      v-if="status === 'recording' || isMonitoring"
      :level="audioLevel"
      :silence-hint="isMonitoring"
    />

    <!-- Bouton moniteur -->
    <Button
      v-if="status === 'idle'"
      :variant="isMonitoring ? 'ghost' : 'ghost'"
      full
      class="text-[11px] py-1"
      :class="isMonitoring ? 'text-warning! hover:bg-warning/20!' : ''"
      @click="emit('toggleMonitor')"
    >
      {{ isMonitoring ? 'Arrêter le test' : "Tester l'audio" }}
    </Button>

    <!-- Options transcription -->
    <TranscribeForm
      v-if="showTranscribeOptions"
      :model="selModel"
      :language="selLang"
      :speakers="selSpeakers"
      :project-id="selProjectId"
      @update:model="emit('update:selModel', $event)"
      @update:language="emit('update:selLang', $event)"
      @update:speakers="emit('update:selSpeakers', $event)"
      @update:project-id="emit('update:selProjectId', $event)"
      @submit="emit('transcribe')"
    />
  </div>
</template>
