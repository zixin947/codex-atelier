<script setup lang="ts">
/* 环形仪表：value 取 0–1，未知时只画轨道。默认插槽放在环心。 */
import { computed } from 'vue'
const props = withDefaults(
  defineProps<{ value: number | null; size?: number; stroke?: number; color?: string }>(),
  { size: 72, stroke: 6, color: 'var(--signal)' },
)
const radius = computed(() => (props.size - props.stroke) / 2)
const length = computed(() => 2 * Math.PI * radius.value)
const filled = computed(() =>
  props.value === null ? 0 : Math.min(1, Math.max(0, props.value)) * length.value,
)
</script>

<template>
  <div class="ring" :style="{ width: `${size}px`, height: `${size}px` }">
    <svg :width="size" :height="size" :viewBox="`0 0 ${size} ${size}`" aria-hidden="true">
      <circle
        :cx="size / 2"
        :cy="size / 2"
        :r="radius"
        fill="none"
        stroke="var(--track)"
        :stroke-width="stroke"
      />
      <circle
        v-if="filled > 0"
        :cx="size / 2"
        :cy="size / 2"
        :r="radius"
        fill="none"
        :stroke="color"
        :stroke-width="stroke"
        :stroke-dasharray="`${filled} ${length}`"
        :transform="`rotate(-90 ${size / 2} ${size / 2})`"
      />
    </svg>
    <div v-if="$slots.default" class="center"><slot /></div>
  </div>
</template>

<style scoped>
.ring {
  position: relative;
  flex-shrink: 0;
}
svg {
  display: block;
}
.center {
  position: absolute;
  inset: 0;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
}
</style>
