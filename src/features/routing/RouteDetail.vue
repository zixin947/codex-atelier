<script setup lang="ts">
/* 选中请求的检修单：基本信息、每一次尝试的结果。 */
import { computed } from 'vue'
import type { EngineRoute } from '../../types/engine'
import { agentLabel, clock, routeState, seconds } from './trace'

const props = defineProps<{ route: EngineRoute | null }>()
const names = computed(
  () => new Map((props.route?.order ?? []).map((step) => [step.provider, step.name])),
)
const stateText = { flight: '处理中', ok: '完成', failed: '失败', canceled: '已取消' }
const failNames: Record<string, string> = {
  rate: '被限流',
  quota: '额度用尽',
  auth: '认证失败',
  net: '网络错误',
  timeout: '超时',
  slow: '迟迟不出字',
  server: '上游错误',
}
</script>

<template>
  <aside class="n-panel raised detail" data-corner="tr" aria-label="请求详情">
    <template v-if="route">
      <header>
        <p class="n-label n-num">ROUTE #{{ route.id }}</p>
        <h2 :class="routeState(route)">{{ stateText[routeState(route)] }}</h2>
      </header>
      <dl class="n-facts">
        <dt>时间</dt>
        <dd class="n-num">{{ clock(route.time) }}</dd>
        <dt>客户端</dt>
        <dd>{{ agentLabel(route.agent) }}</dd>
        <dt>请求模型</dt>
        <dd class="n-num">{{ route.model }}</dd>
        <template v-if="route.group">
          <dt>路由组</dt>
          <dd>{{ route.group.name }}</dd>
        </template>
        <dt>首字</dt>
        <dd class="n-num">{{ seconds(route.ttft) }}</dd>
        <dt>总耗时</dt>
        <dd class="n-num">{{ seconds(route.ms) }}</dd>
        <dt>Token</dt>
        <dd class="n-num">{{ route.tokens?.toLocaleString('zh-CN') ?? '—' }}</dd>
      </dl>
      <p class="n-label">ATTEMPTS · 尝试 {{ route.tries?.length ?? 0 }}</p>
      <ol class="tries">
        <li
          v-for="(step, index) in route.tries ?? []"
          :key="index"
          :class="!step.done ? 'flight' : (step.status ?? 0) >= 400 ? 'failed' : 'ok'"
        >
          <span class="n-num no">{{ index + 1 }}</span>
          <span class="what">
            <b>{{ names.get(step.id) ?? step.id }}</b>
            <small class="n-num">{{ step.served || step.model }}</small>
            <small v-if="step.error" class="why"
              >{{ failNames[step.fail ?? ''] ?? '失败' }}：{{ step.error }}</small
            >
          </span>
          <span class="n-num result"
            >{{ step.done ? step.status || '—' : '…' }}<small>{{ seconds(step.ms) }}</small></span
          >
        </li>
      </ol>
      <p v-if="route.error" class="n-note negative">
        <span>{{ route.error }}</span>
      </p>
    </template>
    <p v-else class="n-empty">选择一条请求查看经过。</p>
  </aside>
</template>

<style scoped>
.detail {
  display: flex;
  flex-direction: column;
  gap: 12px;
  padding: 16px;
}
h2 {
  margin: 4px 0 0;
  font-size: 18px;
}
h2.ok {
  color: var(--positive);
}
h2.failed {
  color: var(--negative);
}
h2.flight {
  color: var(--signal);
}
.tries {
  margin: 0;
  padding: 0;
  list-style: none;
}
.tries li {
  display: grid;
  grid-template-columns: 22px minmax(0, 1fr) auto;
  gap: 10px;
  padding: 8px 0 8px 10px;
  border-left: 2px solid var(--positive);
}
.tries li + li {
  margin-top: 6px;
}
.tries li.failed {
  border-left-color: var(--negative);
}
.tries li.flight {
  border-left-color: var(--signal);
}
.no {
  color: var(--muted);
  font-size: 12px;
}
.what b {
  display: block;
  font-size: 13px;
}
.what small {
  display: block;
  color: var(--muted);
  font-size: 11px;
  overflow-wrap: anywhere;
}
.what .why {
  color: var(--negative);
}
.result {
  font-size: 12px;
  text-align: right;
}
.result small {
  display: block;
  color: var(--muted);
  font-size: 11px;
}
</style>
