<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { engine } from '../../services/engine'
import type { LedgerPage } from '../../types/engine'
import { useEngineAction, useEngineResource } from '../../shared/engine/resource'
import EngineStatus from '../../shared/engine/EngineStatus.vue'
import Readouts, { type Readout } from '../../shared/night/Readouts.vue'
import {
  averageFirstToken,
  cacheRate,
  dateTime,
  money,
  percent,
  tokens,
  totalTokens,
  type Period,
} from './format'

const props = defineProps<{ period: Period }>()
const PAGE = 50
const kind = ref<'all' | 'failed' | 'retried'>('all')
const search = ref('')
const query = ref('')
const offset = ref(0)
const filter = computed(() => {
  const q = new URLSearchParams({ period: props.period })
  if (kind.value === 'failed') q.set('failed', '1')
  if (kind.value === 'retried') q.set('retried', '1')
  if (query.value) q.set('q', query.value)
  return q
})
const { data, error, loading, reload } = useEngineResource(() =>
  engine.get<LedgerPage>(
    `atelier-chatgpt/usage/requests?${filter.value}&offset=${offset.value}&limit=${PAGE}`,
  ),
)
watch(filter, () => {
  offset.value = 0
  void reload()
})
watch(offset, () => void reload())
let typing = 0
watch(search, (value) => {
  clearTimeout(typing)
  typing = window.setTimeout(() => (query.value = value.trim()), 300)
})
const { busy, notice, failure, run, dismiss } = useEngineAction()
async function exportCsv() {
  await run('export', async () => {
    const saved = await engine.post<{ path: string; rows: number }>(
      `atelier-chatgpt/usage/requests/export?${filter.value}`,
    )
    return `已导出 ${saved.rows} 行到 ${saved.path}`
  })
}
const readouts = computed<Readout[]>(() => {
  const d = data.value
  if (!d) return []
  return [
    {
      label: 'TOKENS · 总量',
      value: tokens(totalTokens(d)),
      tone: 'signal',
      hint: `输入 ${tokens(d.input)} · 输出 ${tokens(d.output)}`,
    },
    {
      label: 'REQUESTS · 请求',
      value: String(d.calls),
      tone: d.errors ? 'caution' : undefined,
      hint: d.errors ? `${d.errors} 次失败` : '没有失败',
    },
    {
      label: 'COST · 费用',
      value: money(d.cost, d.unpriced),
      hint: d.unpriced ? `${d.unpriced} 次调用缺少价格` : '全部已计价',
    },
    {
      label: 'CACHE · 缓存命中',
      value: percent(cacheRate(d)),
      hint: `首字平均 ${averageFirstToken(d)}`,
    },
  ]
})
const seconds = (ms?: number) => (ms ? `${(ms / 1000).toFixed(2)} s` : '—')
</script>

<template>
  <div class="toolbar">
    <div class="n-seg" role="group" aria-label="请求结果">
      <button
        v-for="item in [
          { id: 'all', label: '全部' },
          { id: 'failed', label: '失败' },
          { id: 'retried', label: '重试后成功' },
        ] as const"
        :key="item.id"
        type="button"
        :aria-pressed="kind === item.id"
        @click="kind = item.id"
      >
        {{ item.label }}
      </button>
    </div>
    <input
      v-model="search"
      class="n-input"
      type="search"
      placeholder="搜索模型、账号、会话"
      aria-label="搜索请求"
    />
    <button type="button" class="n-btn" :disabled="!!busy || !data?.total" @click="exportCsv">
      {{ busy === 'export' ? '导出中…' : '导出 CSV' }}
    </button>
  </div>
  <EngineStatus
    :loading="loading"
    :error="error"
    :empty="!data"
    :notice="notice"
    :failure="failure"
    @retry="reload"
    @dismiss="dismiss"
  />
  <template v-if="data">
    <Readouts :items="readouts" />
    <section class="n-panel">
      <div class="scroll">
        <table v-if="data.rows?.length" class="n-table">
          <thead>
            <tr>
              <th>时间</th>
              <th>模型</th>
              <th>账号</th>
              <th class="end">输入</th>
              <th class="end">输出</th>
              <th class="end">缓存</th>
              <th class="end">首字</th>
              <th class="end">耗时</th>
              <th class="end">费用</th>
              <th class="end">状态</th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="row in data.rows" :key="`${row.route_id}-${row.t}`">
              <td class="n-num">{{ dateTime(row.t) }}</td>
              <td class="n-num">
                {{ row.model }}<small v-if="row.effort" class="effort">{{ row.effort }}</small>
              </td>
              <td class="account">{{ row.providerAccount || '—' }}</td>
              <td class="end n-num">{{ tokens(row.in) }}</td>
              <td class="end n-num">{{ tokens(row.out) }}</td>
              <td class="end n-num">{{ tokens(row.cache_read) }}</td>
              <td class="end n-num">{{ seconds(row.ttft_ms) }}</td>
              <td class="end n-num">{{ seconds(row.ms) }}</td>
              <td class="end n-num">{{ row.priced ? money(row.cost ?? 0) : '—' }}</td>
              <td class="end n-num" :class="row.status >= 400 ? 'failed' : 'ok'" :title="row.error">
                {{ row.status || '—' }}
              </td>
            </tr>
          </tbody>
        </table>
        <p v-else class="n-empty">这段时间没有符合条件的请求。</p>
      </div>
      <footer v-if="data.total > PAGE" class="pager">
        <span class="n-num"
          >{{ offset + 1 }}–{{ Math.min(offset + PAGE, data.total) }} / {{ data.total }}</span
        >
        <button
          type="button"
          class="n-btn small"
          :disabled="offset === 0 || loading"
          @click="offset = Math.max(0, offset - PAGE)"
        >
          上一页
        </button>
        <button
          type="button"
          class="n-btn small"
          :disabled="offset + PAGE >= data.total || loading"
          @click="offset += PAGE"
        >
          下一页
        </button>
      </footer>
    </section>
  </template>
</template>

<style scoped>
.toolbar {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 10px;
}
.toolbar .n-input {
  flex: 1 1 220px;
  max-width: 360px;
}
.toolbar .n-btn {
  margin-left: auto;
}
.scroll {
  overflow-x: auto;
}
td {
  white-space: nowrap;
}
.account {
  max-width: 220px;
  overflow: hidden;
  text-overflow: ellipsis;
}
.effort {
  margin-left: 6px;
  color: var(--muted);
  font-size: 11px;
}
.ok {
  color: var(--positive);
}
.failed {
  color: var(--negative);
}
.pager {
  display: flex;
  align-items: center;
  justify-content: flex-end;
  gap: 10px;
  padding: 10px 16px;
  border-top: 1px solid var(--hairline);
  color: var(--muted);
  font-size: 12px;
}
</style>
