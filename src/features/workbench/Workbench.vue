<script setup lang="ts">
import NativeModels from '../connections/NativeModels.vue'
import PageHeader from '../../shared/night/PageHeader.vue'

const props = defineProps<{ tab: 'usage' | 'requests' | 'sessions' | 'context' }>()
const tabs = [
  { id: 'usage', path: '/', label: '概览' },
  { id: 'requests', path: '/workbench/requests', label: '请求' },
  { id: 'sessions', path: '/workbench/sessions', label: '会话' },
  { id: 'context', path: '/workbench/context', label: '上下文' },
] as const
const labels = { usage: '概览', requests: '请求', sessions: '会话', context: '上下文' }
</script>
<template>
  <section class="n-page workbench">
    <PageHeader
      sector="01"
      path="WORKSPACE / CHATGPT USAGE"
      title="主工作台"
      en="WORKBENCH"
      description="ChatGPT 账号的用量、请求、会话与上下文，取自 magpie 原版用量页。"
    />
    <nav class="n-tabs" aria-label="ChatGPT 用量目录">
      <RouterLink
        v-for="item in tabs"
        :key="item.id"
        :to="item.path"
        :aria-current="props.tab === item.id ? 'page' : undefined"
        >{{ item.label }}</RouterLink
      >
    </nav>
    <NativeModels view="usage" :usage-tab="tab" :title="`ChatGPT · ${labels[tab]}`" />
  </section>
</template>
