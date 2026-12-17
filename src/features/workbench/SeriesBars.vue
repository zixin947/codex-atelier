<script setup lang="ts">
/* 每个时间桶一根柱：缓存读取与其余 Token 叠放，失败请求在柱顶标红点。 */
import { computed } from 'vue'
import type { UsageBucket } from '../../types/engine'
import { tokens } from './format'

const props = defineProps<{ series: UsageBucket[]; bucket: string }>()
const W = 960
const H = 200
const top = computed(() =>
  Math.max(1, ...props.series.map((b) => b.input + b.output + b.cache_read + b.cache_write)),
)
const bars = computed(() => {
  const step = W / Math.max(1, props.series.length)
  const width = Math.max(2, Math.min(28, step * 0.62))
  return props.series.map((b, index) => {
    const fresh = b.input + b.output + b.cache_write
    const all = fresh + b.cache_read
    const h = (all / top.value) * H
    const hc = (b.cache_read / top.value) * H
    return {
      x: index * step + (step - width) / 2,
      width,
      h,
      hc,
      b,
      title: `${label(b)}：${tokens(all)} Token · ${b.calls} 次请求${b.errors ? ` · ${b.errors} 次失败` : ''}`,
    }
  })
})
function label(b: UsageBucket) {
  const t = new Date(b.time)
  return props.bucket === 'hour'
    ? `${String(t.getHours()).padStart(2, '0')}:00`
    : `${t.getMonth() + 1}/${t.getDate()}`
}
const ticks = computed(() => {
  const every = Math.ceil(props.series.length / 8)
  return bars.value.filter((_, index) => index % every === 0)
})
</script>

<template>
  <svg
    :viewBox="`0 -14 ${W} ${H + 40}`"
    class="bars"
    role="img"
    aria-label="各时段 Token 用量柱状图"
  >
    <line
      v-for="k in 4"
      :key="k"
      x1="0"
      :x2="W"
      :y1="H - (H * k) / 4"
      :y2="H - (H * k) / 4"
      class="grid"
    />
    <text v-for="k in 4" :key="`t${k}`" x="0" :y="H - (H * k) / 4 - 4" class="axis">
      {{ tokens((top * k) / 4) }}
    </text>
    <g v-for="bar in bars" :key="bar.b.time">
      <title>{{ bar.title }}</title>
      <rect :x="bar.x" :y="H - bar.h" :width="bar.width" :height="bar.h - bar.hc" class="fresh" />
      <rect :x="bar.x" :y="H - bar.hc" :width="bar.width" :height="bar.hc" class="cached" />
      <circle
        v-if="bar.b.errors"
        :cx="bar.x + bar.width / 2"
        :cy="H - bar.h - 6"
        r="2.5"
        class="error"
      />
    </g>
    <line x1="0" :x2="W" :y1="H" :y2="H" class="base" />
    <text
      v-for="bar in ticks"
      :key="`x${bar.b.time}`"
      :x="bar.x + bar.width / 2"
      :y="H + 18"
      class="axis middle"
    >
      {{ label(bar.b) }}
    </text>
  </svg>
</template>

<style scoped>
.bars {
  display: block;
  width: 100%;
  height: auto;
  font-family: var(--font-data);
}
.grid {
  stroke: var(--hairline);
  stroke-dasharray: 2 4;
}
.base {
  stroke: var(--rule);
}
.axis {
  fill: var(--faint);
  font-size: 9px;
}
.middle {
  text-anchor: middle;
}
.fresh {
  fill: var(--signal);
}
.cached {
  fill: #fffa0055;
}
.error {
  fill: var(--negative);
}
</style>
