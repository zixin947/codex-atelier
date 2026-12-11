<script setup lang="ts">
/* 迁移页面的页头：区段编号 + 英文路径、中文标题配英文副名、一句边界说明，右侧放页面级操作。 */
defineProps<{
  sector: string
  path: string
  title: string
  en?: string
  description?: string
}>()
</script>

<template>
  <header class="page-header">
    <div class="heading">
      <p class="n-label sector">
        <span aria-hidden="true">▲</span> SECTOR {{ sector }} · {{ path }}
      </p>
      <h1>
        {{ title }}<span v-if="en" class="en">{{ en }}</span>
      </h1>
      <p v-if="description || $slots.description" class="description">
        <slot name="description">{{ description }}</slot>
      </p>
    </div>
    <div v-if="$slots.default" class="actions"><slot /></div>
  </header>
</template>

<style scoped>
.page-header {
  display: flex;
  flex-wrap: wrap;
  justify-content: space-between;
  align-items: flex-end;
  gap: 16px;
}
.heading {
  flex: 1 1 420px;
  min-width: 0;
}
.sector {
  font-size: 11px;
  letter-spacing: 0.16em;
}
.sector span {
  color: var(--signal);
}
h1 {
  display: flex;
  flex-wrap: wrap;
  align-items: baseline;
  gap: 14px;
  margin: 8px 0 4px;
  font-size: 32px;
  font-weight: 700;
  line-height: 1.15;
}
.en {
  color: var(--faint);
  font: 500 14px var(--font-label);
  letter-spacing: 0.12em;
}
.description {
  margin: 0;
  color: var(--muted);
  font-size: 13px;
  line-height: 1.55;
}
.actions {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}
</style>
