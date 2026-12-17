<script setup lang="ts">
import { computed, watch } from 'vue'
import { engine } from '../../services/engine'
import type { UsageGroup, UsagePage } from '../../types/engine'
import { useEngineResource } from '../../shared/engine/resource'
import EngineStatus from '../../shared/engine/EngineStatus.vue'
import Readouts, { type Readout } from '../../shared/night/Readouts.vue'
import QuotaCards from './QuotaCards.vue'
import SeriesBars from './SeriesBars.vue'
import {
  averageFirstToken,
  cacheRate,
  money,
  percent,
  tokens,
  totalTokens,
  type Period,
} from './format'

const props = defineProps<{ period: Period }>()
const { data, error, loading, reload } = useEngineResource(() =>
  engine.get<UsagePage>(`atelier-chatgpt/usage?period=${props.period}`),
)
watch(
  () => props.period,
  () => void reload(),
)

const readouts = computed<Readout[]>(() => {
  const d = data.value
  if (!d) return []
  return [
    {
      label: 'TOKENS · 总量',
      value: tokens(totalTokens(d)),
      tone: 'signal',
      hint: `输入 ${tokens(d.input)} · 输出 ${tokens(d.output)} · 缓存 ${tokens(d.cache_read)}`,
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
const share = (group: UsageGroup) =>
  data.value ? totalTokens(group) / Math.max(1, totalTokens(data.value)) : 0
</script>

<template>
  <QuotaCards />
  <EngineStatus :loading="loading" :error="error" :empty="!data" @retry="reload" />
  <template v-if="data">
    <Readouts :items="readouts" />
    <section class="n-panel chart">
      <header class="head">
        <p class="n-label">
          TOKENS · 按{{ data.bucket === 'hour' ? '小时' : data.bucket === 'week' ? '周' : '天' }}
        </p>
        <p class="legend">
          <span class="key fresh" />输入、输出 <span class="key cached" />缓存读取
          <span class="key error" />有失败
        </p>
      </header>
      <SeriesBars v-if="data.calls" :series="data.series ?? []" :bucket="data.bucket" />
      <p v-else class="n-empty">这段时间没有 ChatGPT 用量。</p>
    </section>
    <div v-if="data.calls" class="split">
      <section
        v-for="part in [
          { key: 'models', title: 'MODELS · 按模型', rows: data.models ?? [] },
          { key: 'accounts', title: 'ACCOUNTS · 按账号', rows: data.accounts ?? [] },
        ]"
        :key="part.key"
        class="n-panel breakdown"
      >
        <p class="n-label">{{ part.title }}</p>
        <ol>
          <li v-for="row in part.rows" :key="row.id">
            <span class="name">{{ row.name || '未记录账号' }}</span>
            <span class="n-num value">{{ tokens(totalTokens(row)) }}</span>
            <span class="track"><i :style="{ width: `${share(row) * 100}%` }" /></span>
            <small class="n-num">
              {{ row.calls }} 次请求<template v-if="row.errors">
                · {{ row.errors }} 次失败</template
              >
              · 命中 {{ percent(cacheRate(row)) }} · {{ money(row.cost, row.unpriced) }}
            </small>
          </li>
        </ol>
      </section>
    </div>
  </template>
</template>

<style scoped>
.chart {
  padding: 16px;
}
.head {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  margin-bottom: 12px;
}
.legend {
  display: flex;
  align-items: center;
  gap: 6px;
  margin: 0;
  color: var(--muted);
  font-size: 11px;
}
.key {
  display: inline-block;
  width: 10px;
  height: 10px;
  margin-left: 8px;
}
.key.fresh {
  background: var(--signal);
}
.key.cached {
  background: #fffa0055;
}
.key.error {
  border-radius: 50%;
  background: var(--negative);
}
.split {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(340px, 1fr));
  gap: 16px;
}
.breakdown {
  padding: 16px;
}
ol {
  margin: 12px 0 0;
  padding: 0;
  list-style: none;
}
li {
  display: grid;
  grid-template-columns: minmax(0, 1fr) auto;
  gap: 4px 12px;
  padding: 10px 0;
  border-top: 1px solid var(--hairline);
}
.name {
  overflow: hidden;
  font-size: 13px;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.value {
  font-size: 13px;
}
.track {
  grid-column: 1 / -1;
  height: 4px;
  background: var(--track);
}
.track i {
  display: block;
  height: 100%;
  background: var(--signal);
}
small {
  grid-column: 1 / -1;
  color: var(--muted);
  font-size: 11px;
}
</style>
