<script setup lang="ts">
import { computed } from 'vue'

/* 机械计数器：每一位是一条 0–9 的数字带，数值变化时整条滚到位后硬停。
   高位补零并压暗。只负责显示，读数由外层的 progressbar 提供给辅助技术。 */

const props = defineProps<{ value: number; digits: number }>()

const reels = computed(() => {
  const text = String(Math.max(0, Math.floor(props.value))).padStart(props.digits, '0')
  const lead = text.length - String(Number(text)).length
  return [...text].map((digit, index) => ({ digit: Number(digit), lead: index < lead }))
})
</script>

<template>
  <span class="mnt-counter" aria-hidden="true">
    <span
      v-for="(reel, index) in reels"
      :key="index"
      class="mnt-counter-digit"
      :data-digit="reel.digit"
      :data-lead="reel.lead || undefined"
    >
      <span class="mnt-counter-reel" :style="{ transform: `translateY(${reel.digit * -10}%)` }">
        <i v-for="n in 10" :key="n">{{ n - 1 }}</i>
      </span>
    </span>
  </span>
</template>
