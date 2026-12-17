<script setup lang="ts">
/* 最近调用：引擎保留的末尾若干条，完整路由过程在「路由」页查看。 */
import { computed } from 'vue'
import type { EngineProvider, GatewayCall } from '../../types/engine'

const props = defineProps<{ calls: GatewayCall[]; providers: EngineProvider[] }>()
const rows = computed(() => [...props.calls].reverse().slice(0, 12))
const providerName = (id: string) => props.providers.find((p) => p.id === id)?.name ?? id
const time = (value: string) =>
  new Date(value).toLocaleTimeString('zh-CN', {
    hour: '2-digit',
    minute: '2-digit',
    second: '2-digit',
  })
const tokens = (call: GatewayCall) => {
  const total = (call.usage?.input ?? 0) + (call.usage?.output ?? 0)
  return total ? total.toLocaleString('zh-CN') : '—'
}
</script>

<template>
  <section class="n-panel recent">
    <header class="head">
      <p class="n-label">RECENT CALLS · 最近调用</p>
      <RouterLink class="n-link" to="/routing">查看完整路由记录</RouterLink>
    </header>
    <div class="scroll">
      <table v-if="rows.length" class="n-table">
        <thead>
          <tr>
            <th>时间</th>
            <th>客户端</th>
            <th>请求模型</th>
            <th>实际供应商</th>
            <th class="end">耗时</th>
            <th class="end">Token</th>
            <th class="end">结果</th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="call in rows" :key="call.id">
            <td class="n-num">{{ time(call.time) }}</td>
            <td>{{ call.agent || '未知' }}</td>
            <td class="n-num">{{ call.model }}</td>
            <td>
              {{ providerName(call.provider) }}
              <small v-if="call.usage?.served" class="n-num">{{ call.usage.served }}</small>
            </td>
            <td class="end n-num">{{ call.ms }} ms</td>
            <td class="end n-num">{{ tokens(call) }}</td>
            <td class="end n-num" :class="call.status >= 400 || call.error ? 'bad' : 'good'">
              {{ call.status || '中断' }}
            </td>
          </tr>
        </tbody>
      </table>
      <p v-else class="n-empty">网关还没有处理过请求。</p>
    </div>
  </section>
</template>

<style scoped>
.head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 14px 18px;
  border-bottom: 1px solid var(--hairline);
  font-size: 12px;
}
.scroll {
  overflow-x: auto;
}
td small {
  display: block;
  color: var(--muted);
  font-size: 11px;
}
.good {
  color: var(--positive);
}
.bad {
  color: var(--negative);
}
</style>
