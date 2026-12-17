<script setup lang="ts">
import { computed } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import PageHeader from '../../shared/night/PageHeader.vue'
import UsageOverview from './UsageOverview.vue'
import RequestLedger from './RequestLedger.vue'
import SessionList from './SessionList.vue'
import ContextTune from './ContextTune.vue'
import { periods, type Period } from './format'

type Tab = 'usage' | 'requests' | 'sessions' | 'context'
const props = defineProps<{ tab: Tab }>()
const route = useRoute()
const router = useRouter()
const tabs = [
  { id: 'usage', path: '/', label: '概览' },
  { id: 'requests', path: '/workbench/requests', label: '请求' },
  { id: 'sessions', path: '/workbench/sessions', label: '会话' },
  { id: 'context', path: '/workbench/context', label: '上下文' },
] as const
const period = computed<Period>(() =>
  periods.some((item) => item.id === route.query.period)
    ? (route.query.period as Period)
    : defaults[props.tab],
)
const choices = computed(() =>
  props.tab === 'context' ? periods.filter((item) => item.id !== 'all') : periods,
)
/* 各标签的默认时段沿用原用量页：概览与请求看今天，会话 30 天，上下文 7 天。 */
const defaults: Record<Tab, Period> = {
  usage: 'today',
  requests: 'today',
  sessions: '30d',
  context: '7d',
}
function pick(id: Period) {
  void router.replace({ query: { ...route.query, period: id } })
}
</script>

<template>
  <section class="n-page workbench">
    <PageHeader
      sector="01"
      path="WORKSPACE / CHATGPT USAGE"
      title="主工作台"
      en="WORKBENCH"
      description="ChatGPT 账号的用量、请求、会话与上下文。"
    >
      <div class="n-seg" role="group" aria-label="统计时段">
        <button
          v-for="item in choices"
          :key="item.id"
          type="button"
          :aria-pressed="period === item.id"
          @click="pick(item.id)"
        >
          {{ item.label }}
        </button>
      </div>
    </PageHeader>
    <nav class="n-tabs" aria-label="主工作台目录">
      <RouterLink
        v-for="item in tabs"
        :key="item.id"
        :to="{ path: item.path, query: route.query.period ? { period: route.query.period } : {} }"
        :aria-current="props.tab === item.id ? 'page' : undefined"
        >{{ item.label }}</RouterLink
      >
    </nav>
    <p class="scope">
      仅统计 ChatGPT 账号记录；无法确认账号来源的历史不会按模型名称推断。
      <RouterLink class="n-link" :to="`/gateway/console?view=usage&tab=${tab}&scope=chatgpt`"
        >在引擎控制台查看完整用量页</RouterLink
      >
    </p>
    <UsageOverview v-if="tab === 'usage'" :period="period" />
    <RequestLedger v-else-if="tab === 'requests'" :period="period" />
    <SessionList v-else-if="tab === 'sessions'" :period="period" />
    <ContextTune v-else :period="period" />
  </section>
</template>

<style scoped>
.scope {
  margin: 0;
  color: var(--muted);
  font-size: 12px;
}
.scope .n-link {
  margin-left: 8px;
}
</style>
