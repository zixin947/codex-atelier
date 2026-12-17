<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { engine } from '../../services/engine'
import type { RouteHistory } from '../../types/engine'
import { useEngineResource } from '../../shared/engine/resource'
import EngineStatus from '../../shared/engine/EngineStatus.vue'
import PageHeader from '../../shared/night/PageHeader.vue'
import Readouts, { type Readout } from '../../shared/night/Readouts.vue'
import Blueprint from './Blueprint.vue'
import RouteLog from './RouteLog.vue'
import RouteDetail from './RouteDetail.vue'
import { agentLabel, routeState, useTrace } from './trace'

const blueprint = ref<InstanceType<typeof Blueprint>>()
const { routes, totals, connected, error, reconnect } = useTrace((route) =>
  blueprint.value?.launch(route),
)
const view = ref<'live' | 'history'>('live')
const filter = ref<{ kind: 'all' | 'rerouted' | 'failed' | 'agent' | 'provider'; id?: string }>({
  kind: 'all',
})
const picked = ref<number | null>(null)

const shown = computed(() =>
  routes.value.filter((route) => {
    const f = filter.value
    if (f.kind === 'rerouted') return (route.tries?.length ?? 0) > 1
    if (f.kind === 'failed') return routeState(route) === 'failed'
    if (f.kind === 'agent') return (route.agent || '未知') === f.id
    if (f.kind === 'provider') return route.tries?.some((step) => step.id === f.id)
    return true
  }),
)
const selected = computed(
  () => routes.value.find((route) => route.id === picked.value) ?? shown.value[0] ?? null,
)
const readouts = computed<Readout[]>(() => [
  {
    label: 'REQUESTS · 累计请求',
    value: String(totals.value.requests),
    tone: 'signal',
    hint: '本次引擎运行以来',
  },
  {
    label: 'IN FLIGHT · 在途',
    value: String(routes.value.filter((r) => !r.done).length),
    hint: '正在处理的请求',
  },
  {
    label: 'REROUTED · 改道',
    value: String(totals.value.rerouted),
    tone: totals.value.rerouted ? 'caution' : undefined,
    hint: '首选失败后换到其他成员',
  },
  {
    label: 'ERRORS · 失败',
    value: String(totals.value.errors),
    tone: totals.value.errors ? 'negative' : undefined,
    hint: '所有成员都没有成功',
  },
])
const providerNames = computed(
  () =>
    new Map(
      routes.value.flatMap((route) =>
        (route.order ?? []).map((step) => [step.provider, step.name]),
      ),
    ),
)
function pickDevice(kind: 'agent' | 'provider', id: string) {
  filter.value =
    filter.value.kind === kind && filter.value.id === id ? { kind: 'all' } : { kind, id }
}

/* 历史：按天读取引擎落盘的路由记录。 */
const day = ref('')
const history = useEngineResource(() =>
  engine.get<RouteHistory>(`gateway/history${day.value ? `?day=${day.value}` : ''}`),
)
watch(day, () => void history.reload())
const historyPicked = ref<number | null>(null)
const historyRoutes = computed(() =>
  [...(history.data.value?.routes ?? [])].sort((a, b) => b.id - a.id),
)
const historySelected = computed(
  () =>
    historyRoutes.value.find((route) => route.id === historyPicked.value) ??
    historyRoutes.value[0] ??
    null,
)
watch(
  () => history.data.value?.days,
  (days) => {
    if (!day.value && days?.length) day.value = days[0]!.day
  },
)
</script>

<template>
  <section class="n-page routing">
    <PageHeader
      sector="05"
      path="ROUTING / LIVE BLUEPRINT"
      title="路由"
      en="ROUTING"
      description="每个请求从 Agent 进入网关、再分发到供应商的实时经过。只显示网关记录到的数据，缺失项为 —。"
    >
      <div class="n-seg" role="group" aria-label="路由视图">
        <button type="button" :aria-pressed="view === 'live'" @click="view = 'live'">实时</button>
        <button type="button" :aria-pressed="view === 'history'" @click="view = 'history'">
          历史
        </button>
      </div>
    </PageHeader>

    <template v-if="view === 'live'">
      <p v-if="error" class="n-note negative" role="alert">
        <span>实时连接中断：{{ error }}。下面保留的是中断前的记录。</span>
        <button type="button" class="n-link" @click="reconnect">重新连接</button>
      </p>
      <Readouts :items="readouts" />
      <div class="stage">
        <div class="n-panel board" data-corner="tl">
          <Blueprint
            ref="blueprint"
            :routes="routes"
            :selected="selected"
            :connected="connected"
            @pick="pickDevice"
          />
        </div>
        <RouteDetail :route="selected" />
      </div>
      <section class="n-panel log">
        <header class="log-head">
          <p class="n-label">ROUTE LOG · 最近 {{ routes.length }} 条</p>
          <div class="chips">
            <button
              v-for="item in [
                { kind: 'all', name: '全部' },
                { kind: 'rerouted', name: '改道' },
                { kind: 'failed', name: '失败' },
              ] as const"
              :key="item.kind"
              type="button"
              class="n-chip"
              :aria-pressed="filter.kind === item.kind"
              @click="filter = { kind: item.kind }"
            >
              <span>{{ item.name }}</span>
            </button>
            <button
              v-if="filter.kind === 'agent' || filter.kind === 'provider'"
              type="button"
              class="n-chip"
              aria-pressed="true"
              @click="filter = { kind: 'all' }"
            >
              <span>{{
                filter.kind === 'agent'
                  ? `客户端：${agentLabel(filter.id)}`
                  : `供应商：${providerNames.get(filter.id!) ?? filter.id}`
              }}</span
              ><span>×</span>
            </button>
          </div>
        </header>
        <RouteLog
          :routes="shown"
          :selected="selected?.id ?? null"
          :empty="connected ? '还没有符合条件的请求。' : '正在连接网关…'"
          @pick="picked = $event"
        />
      </section>
    </template>

    <template v-else>
      <EngineStatus
        :loading="history.loading.value"
        :error="history.error.value"
        :empty="!history.data.value"
        @retry="history.reload"
      />
      <div v-if="history.data.value" class="stage">
        <section class="n-panel log">
          <header class="log-head">
            <p class="n-label">HISTORY · 按天</p>
            <select v-model="day" class="n-select" aria-label="选择日期">
              <option
                v-for="item in history.data.value.days ?? []"
                :key="item.day"
                :value="item.day"
              >
                {{ item.day }} · {{ item.requests }} 条
              </option>
            </select>
          </header>
          <RouteLog
            :routes="historyRoutes"
            :selected="historySelected?.id ?? null"
            empty="这一天没有落盘的路由记录。"
            @pick="historyPicked = $event"
          />
        </section>
        <RouteDetail :route="historySelected" />
      </div>
    </template>
  </section>
</template>

<style scoped>
.stage {
  display: grid;
  grid-template-columns: minmax(0, 1fr) 320px;
  align-items: start;
  gap: 16px;
}
@media (max-width: 1180px) {
  .stage {
    grid-template-columns: minmax(0, 1fr);
  }
}
.board {
  overflow: hidden;
}
.log-head {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  padding: 12px 16px;
  border-bottom: 1px solid var(--hairline);
}
.chips {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}
</style>
