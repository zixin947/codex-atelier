<script setup lang="ts">
/* 会话统计取自 Codex 自己的会话文件（与原用量页「会话」相同的数据源），只含 ChatGPT 账号的会话。 */
import { computed, ref, watch } from 'vue'
import { engine } from '../../services/engine'
import type { SessionOverview, SessionSummary } from '../../types/engine'
import { useEngineResource } from '../../shared/engine/resource'
import EngineStatus from '../../shared/engine/EngineStatus.vue'
import Readouts, { type Readout } from '../../shared/night/Readouts.vue'
import { dateTime, money, tokens, type Period } from './format'

const props = defineProps<{ period: Period }>()
const days = computed(() => ({ today: 1, '7d': 7, '30d': 30, all: 0 })[props.period])
const { data, error, loading, reload } = useEngineResource(() =>
  engine.get<SessionOverview>(`atelier-chatgpt/sessions/overview?days=${days.value}`),
)
watch(days, () => void reload())
const by = ref<'tokens' | 'cost' | 'active'>('tokens')
const top = computed(() => data.value?.top?.[by.value] ?? [])
const readouts = computed<Readout[]>(() => {
  const d = data.value
  if (!d) return []
  return [
    {
      label: 'SESSIONS · 会话',
      value: String(d.count),
      tone: 'signal',
      hint: '这段时间有活动的会话',
    },
    { label: 'MEDIAN · 中位', value: tokens(d.median), hint: '居中会话的输入与输出 Token' },
    { label: 'P90 · 九成以内', value: tokens(d.p90), hint: '九成会话不超过这个 Token 数' },
    {
      label: 'TOOLS · 工具调用',
      value: String(d.tools?.calls ?? 0),
      hint: `${d.tools?.sessions ?? 0} 个会话调用过工具`,
    },
  ]
})
const peak = computed(() => Math.max(1, ...(data.value?.days ?? [])))
const spent = (s: SessionSummary) => s.input + s.output
const active = (seconds: number) => {
  const minutes = Math.round(seconds / 60)
  return minutes >= 60 ? `${Math.floor(minutes / 60)} 小时 ${minutes % 60} 分` : `${minutes} 分`
}
</script>

<template>
  <EngineStatus :loading="loading" :error="error" :empty="!data" @retry="reload" />
  <template v-if="data">
    <p v-if="!data.count" class="n-panel n-empty">这段时间没有 ChatGPT 会话。</p>
    <template v-else>
      <Readouts :items="readouts" />
      <section v-if="(data.days?.length ?? 0) > 1" class="n-panel daily">
        <p class="n-label">ACTIVE · 每天在用的会话</p>
        <div class="days" role="img" :aria-label="`每天在用的会话，最多 ${peak} 个`">
          <span
            v-for="(count, index) in data.days ?? []"
            :key="index"
            :style="{ height: `${(count / peak) * 100}%` }"
            :title="`${count} 个会话`"
          />
        </div>
      </section>
      <section class="n-panel">
        <header class="head">
          <p class="n-label">TOP · 花费最多的会话</p>
          <div class="n-seg" role="group" aria-label="排序方式">
            <button
              v-for="item in [
                { id: 'tokens', label: 'Token' },
                { id: 'cost', label: '费用' },
                { id: 'active', label: '在用时长' },
              ] as const"
              :key="item.id"
              type="button"
              :aria-pressed="by === item.id"
              @click="by = item.id"
            >
              {{ item.label }}
            </button>
          </div>
        </header>
        <div class="scroll">
          <table class="n-table">
            <thead>
              <tr>
                <th>会话</th>
                <th>模型</th>
                <th>最后活动</th>
                <th class="end">提问</th>
                <th class="end">工具调用</th>
                <th class="end">在用时长</th>
                <th class="end">Token</th>
                <th class="end">费用</th>
              </tr>
            </thead>
            <tbody>
              <tr v-for="s in top" :key="s.key">
                <td class="title">
                  <b :title="s.title">{{ s.title || s.id }}</b>
                  <small v-if="s.cwd" class="n-num">{{ s.cwd }}</small>
                </td>
                <td class="n-num">{{ (s.models ?? []).join('、') || '—' }}</td>
                <td class="n-num">{{ dateTime(s.last) }}</td>
                <td class="end n-num">{{ s.prompts }}</td>
                <td class="end n-num">{{ s.tool_calls }}</td>
                <td class="end n-num">{{ active(s.active) }}</td>
                <td class="end n-num">{{ tokens(spent(s)) }}</td>
                <td class="end n-num">{{ s.priced ? money(s.cost) : '—' }}</td>
              </tr>
            </tbody>
          </table>
        </div>
      </section>
    </template>
  </template>
</template>

<style scoped>
.daily {
  padding: 16px;
}
.days {
  display: flex;
  align-items: flex-end;
  gap: 3px;
  height: 80px;
  margin-top: 12px;
  border-bottom: 1px solid var(--rule);
}
.days span {
  flex: 1;
  min-height: 1px;
  background: var(--signal);
}
.head {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  padding: 12px 16px;
  border-bottom: 1px solid var(--hairline);
}
.scroll {
  overflow-x: auto;
}
td {
  white-space: nowrap;
}
.title {
  max-width: 320px;
}
.title b,
.title small {
  display: block;
  overflow: hidden;
  text-overflow: ellipsis;
}
.title b {
  font-weight: 500;
}
.title small {
  color: var(--muted);
  font-size: 11px;
}
</style>
