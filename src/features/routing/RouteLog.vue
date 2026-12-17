<script setup lang="ts">
import type { EngineRoute } from '../../types/engine'
import { agentLabel, clock, routeState, seconds } from './trace'

defineProps<{ routes: EngineRoute[]; selected: number | null; empty: string }>()
const emit = defineEmits<{ pick: [id: number] }>()
const tone = { flight: 'flight', ok: 'ok', failed: 'failed', canceled: 'muted' }
const text = { flight: '处理中', ok: '完成', failed: '失败', canceled: '已取消' }
function path(route: EngineRoute) {
  const names = new Map((route.order ?? []).map((step) => [step.provider, step.name]))
  return (route.tries ?? []).map((step) => names.get(step.id) ?? step.id).join(' → ') || '—'
}
</script>

<template>
  <div class="scroll">
    <table v-if="routes.length" class="n-table">
      <thead>
        <tr>
          <th>时间</th>
          <th>客户端</th>
          <th>请求模型</th>
          <th>经过</th>
          <th class="end">首字</th>
          <th class="end">耗时</th>
          <th class="end">Token</th>
          <th class="end">结果</th>
        </tr>
      </thead>
      <tbody>
        <tr
          v-for="route in routes"
          :key="route.id"
          :class="{ selected: selected === route.id }"
          tabindex="0"
          @click="emit('pick', route.id)"
          @keydown.enter="emit('pick', route.id)"
        >
          <td class="n-num">{{ clock(route.time) }}</td>
          <td>{{ agentLabel(route.agent) }}</td>
          <td class="n-num">{{ route.model }}</td>
          <td>
            {{ path(route) }}
            <span v-if="(route.tries?.length ?? 0) > 1" class="n-tag caution">改道</span>
          </td>
          <td class="end n-num">{{ seconds(route.ttft) }}</td>
          <td class="end n-num">{{ seconds(route.ms) }}</td>
          <td class="end n-num">{{ route.tokens?.toLocaleString('zh-CN') ?? '—' }}</td>
          <td class="end" :class="tone[routeState(route)]">
            {{ text[routeState(route)]
            }}<template v-if="route.status"> · {{ route.status }}</template>
          </td>
        </tr>
      </tbody>
    </table>
    <p v-else class="n-empty">{{ empty }}</p>
  </div>
</template>

<style scoped>
.scroll {
  overflow-x: auto;
}
td.n-num,
td.end {
  white-space: nowrap;
}
tbody tr {
  cursor: pointer;
}
tbody tr:focus-visible {
  outline: 2px solid var(--focus);
  outline-offset: -2px;
}
.ok {
  color: var(--positive);
}
.failed {
  color: var(--negative);
}
.flight {
  color: var(--signal);
}
.muted {
  color: var(--muted);
}
.n-tag {
  margin-left: 6px;
}
</style>
