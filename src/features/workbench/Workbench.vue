<script setup lang="ts">
import NativeModels from '../connections/NativeModels.vue'
const props = withDefaults(defineProps<{ tab?: 'usage' | 'requests' | 'sessions' | 'context' }>(), {
  tab: 'usage',
})
/* 四个目录原来挂在侧栏的二级菜单里；图标侧栏放不下二级目录，改为页内页签。 */
const tabs = [
  { id: 'usage', path: '/', label: '概览' },
  { id: 'requests', path: '/workbench/requests', label: '请求' },
  { id: 'sessions', path: '/workbench/sessions', label: '会话' },
  { id: 'context', path: '/workbench/context', label: '上下文' },
] as const
const labels = { usage: '概览', requests: '请求', sessions: '会话', context: '上下文' }
</script>

<template>
  <section class="workbench">
    <nav class="workbench-tabs" aria-label="ChatGPT 用量目录">
      <RouterLink
        v-for="item in tabs"
        :key="item.id"
        :to="item.path"
        :class="{ selected: props.tab === item.id }"
        :aria-current="props.tab === item.id ? 'page' : undefined"
        >{{ item.label }}</RouterLink
      >
    </nav>
    <NativeModels view="usage" :usage-tab="tab" :title="`ChatGPT · ${labels[tab]}`" />
  </section>
</template>

<style scoped>
.workbench-tabs {
  flex-direction: row;
  gap: 4px;
  margin: 24px 28px 0;
  border-bottom: 1px solid var(--hairline);
}
.workbench-tabs a {
  min-height: 36px;
  padding: 6px 14px;
  color: var(--muted);
  border-bottom: 2px solid transparent;
  margin-bottom: -1px;
}
.workbench-tabs a:hover {
  background: transparent;
  color: var(--ink);
}
.workbench-tabs a.selected {
  background: transparent;
  color: var(--ink);
  font-weight: 700;
  border-bottom-color: var(--ink);
}
.workbench-tabs a.selected::before {
  content: none;
}
</style>
