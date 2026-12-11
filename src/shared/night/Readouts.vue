<script setup lang="ts">
/* 读数条：一组并排的关键数字，标签用「英文 · 中文」，数值等宽字体。 */
export interface Readout {
  label: string
  value: string
  hint?: string
  tone?: 'signal' | 'positive' | 'caution' | 'negative'
}
defineProps<{ items: Readout[] }>()
</script>

<template>
  <dl class="n-panel readouts" data-corner="tl">
    <div v-for="item in items" :key="item.label" class="readout">
      <dt class="n-label">{{ item.label }}</dt>
      <dd class="n-num value" :class="item.tone">{{ item.value }}</dd>
      <dd v-if="item.hint" class="hint">{{ item.hint }}</dd>
    </div>
  </dl>
</template>

<style scoped>
.readouts {
  display: flex;
  flex-wrap: wrap;
  row-gap: 14px;
  margin: 0;
  padding: 14px 0;
}
.readout {
  flex: 1 1 140px;
  min-width: 0;
  padding: 0 20px;
}
.readout + .readout {
  border-left: 1px solid var(--hairline);
}
dd {
  margin: 0;
}
.value {
  overflow: hidden;
  font-size: 28px;
  font-weight: 600;
  line-height: 1.25;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.value.signal {
  color: var(--signal);
}
.value.positive {
  color: var(--positive);
}
.value.caution {
  color: var(--caution);
}
.value.negative {
  color: var(--negative);
}
.hint {
  color: var(--muted);
  font-size: 11px;
}
</style>
