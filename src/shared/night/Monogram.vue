<script setup lang="ts">
/* 对象铭牌：取名称首字做成等宽方块，不使用第三方品牌图标。 */
import { computed } from 'vue'
const props = defineProps<{ name: string; tone?: 'signal' | 'muted' }>()
const mark = computed(() => {
  const name = props.name.trim()
  if (!name) return '—'
  if (/^[\x00-\x7f]/.test(name)) {
    const words = name.split(/[^A-Za-z0-9]+/).filter(Boolean)
    return (
      words.length > 1 ? words[0]![0]! + words[1]![0]! : (words[0] ?? name).slice(0, 2)
    ).toUpperCase()
  }
  return name.slice(0, 1)
})
</script>

<template>
  <span class="monogram" :class="tone" aria-hidden="true">{{ mark }}</span>
</template>

<style scoped>
.monogram {
  display: inline-grid;
  flex-shrink: 0;
  place-items: center;
  width: 32px;
  height: 32px;
  border: 1px solid var(--rule);
  background: var(--inset);
  color: var(--ink);
  font: 600 12px var(--font-data);
}
.monogram.signal {
  border-color: var(--signal);
  color: var(--signal);
}
.monogram.muted {
  color: var(--faint);
}
</style>
