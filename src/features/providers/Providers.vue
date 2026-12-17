<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { engine } from '../../services/engine'
import type { EngineProvider, ProvidersState } from '../../types/engine'
import { useEngineAction, useEngineResource } from '../../shared/engine/resource'
import EngineStatus from '../../shared/engine/EngineStatus.vue'
import PageHeader from '../../shared/night/PageHeader.vue'
import Readouts, { type Readout } from '../../shared/night/Readouts.vue'
import Monogram from '../../shared/night/Monogram.vue'
import Icon from '../../shared/components/Icon.vue'
import ProviderBench from './ProviderBench.vue'
import ProviderIntake from './ProviderIntake.vue'
import { protocolsOf } from './draft'

const route = useRoute()
const router = useRouter()
const { data, error, loading, reload, accept } = useEngineResource(() =>
  engine.get<ProvidersState>('providers'),
)
const { busy, notice, failure, run, dismiss } = useEngineAction()

const providers = computed(() => data.value?.providers ?? [])
const intake = computed(() => route.query.new !== undefined)
const selected = computed(
  () => providers.value.find((p) => p.id === route.query.id) ?? providers.value[0] ?? null,
)
const readouts = computed<Readout[]>(() => {
  const on = providers.value.filter((p) => !p.off)
  const broken = on.filter((p) => !p.ready || p.listError).length
  return [
    {
      label: 'ONLINE · 启用',
      value: String(on.length),
      hint: `共 ${providers.value.length} 家供应商`,
      tone: 'signal',
    },
    {
      label: 'MODELS · 开放模型',
      value: String(on.reduce((sum, p) => sum + p.exposed, 0)),
      hint: '对 Agent 可见的模型数',
    },
    {
      label: 'KEYS · 在用密钥',
      value: String(
        on.reduce((sum, p) => sum + (p.keyList ?? []).filter((key) => key.on).length, 0),
      ),
      hint: '启用中的供应商合计',
    },
    {
      label: 'ATTENTION · 待处理',
      value: String(broken),
      hint: broken ? '缺密钥或模型清单读取失败' : '启用中的供应商均就绪',
      tone: broken ? 'caution' : undefined,
    },
  ]
})

function stateOf(p: EngineProvider) {
  if (p.off) return '已停用'
  if (!p.ready) return '缺密钥'
  if (p.listError) return '清单失败'
  return `${p.exposed} 个模型`
}
function open(id: string) {
  void router.replace({ path: '/providers', query: { id } })
}
async function move(index: number, step: number) {
  const order = providers.value.map((p) => p.id)
  const [id] = order.splice(index, 1)
  order.splice(index + step, 0, id!)
  await run('arrange', async () => {
    accept(await engine.post<ProvidersState>('providers/arrange', { order }))
  })
}
function adopt(state: ProvidersState, id?: string) {
  accept(state)
  if (id !== undefined) open(id)
}
const arranging = ref(false)
watch(intake, () => (arranging.value = false))
</script>

<template>
  <section class="n-page providers">
    <PageHeader
      sector="04"
      path="ROUTING / UPSTREAM RACK"
      title="供应商"
      en="PROVIDERS"
      description="登记上游接口与密钥。改动只写入本机引擎，不修改 Codex 配置。"
    >
      <button
        v-if="data"
        type="button"
        class="n-btn primary"
        :disabled="intake"
        @click="router.replace({ path: '/providers', query: { new: '' } })"
      >
        <Icon name="plus" :size="14" />接入供应商
      </button>
    </PageHeader>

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
      <div class="n-bay">
        <nav class="n-panel n-rack" aria-label="供应商列表">
          <div class="n-rack-head">
            <p class="n-label">UPSTREAM · {{ providers.length }}</p>
            <button
              v-if="providers.length > 1"
              type="button"
              class="n-btn small quiet"
              :aria-pressed="arranging"
              @click="arranging = !arranging"
            >
              {{ arranging ? '完成' : '排序' }}
            </button>
          </div>
          <ul v-if="providers.length" class="n-rack-list">
            <li v-for="(p, index) in providers" :key="p.id">
              <button
                type="button"
                class="n-rack-row"
                :aria-current="!intake && selected?.id === p.id"
                @click="open(p.id)"
              >
                <Monogram :name="p.name" :tone="p.off ? 'muted' : undefined" />
                <span>
                  <span class="name">{{ p.name }}</span>
                  <span class="sub">{{ p.host || protocolsOf(p).join(' / ') }}</span>
                </span>
                <span class="tail" :class="{ attention: !p.off && (!p.ready || p.listError) }">{{
                  stateOf(p)
                }}</span>
              </button>
              <span v-if="arranging" class="order">
                <button
                  type="button"
                  :aria-label="`上移 ${p.name}`"
                  :disabled="index === 0 || !!busy"
                  @click="move(index, -1)"
                >
                  <Icon name="chevron" :size="12" />
                </button>
                <button
                  type="button"
                  :aria-label="`下移 ${p.name}`"
                  :disabled="index === providers.length - 1 || !!busy"
                  @click="move(index, 1)"
                >
                  <Icon name="chevron" :size="12" />
                </button>
              </span>
            </li>
          </ul>
          <p v-else class="n-empty">还没有供应商。</p>
        </nav>

        <ProviderIntake v-if="intake || !selected" :presets="data.presets" @added="adopt" />
        <ProviderBench
          v-else
          :key="selected.id"
          :provider="selected"
          @changed="adopt"
          @reload="reload"
        />
      </div>
    </template>
  </section>
</template>

<style scoped>
.attention {
  color: var(--caution);
}
.order {
  display: flex;
  flex-direction: column;
  border-left: 1px solid var(--hairline);
}
.order button {
  flex: 1;
  width: 30px;
  padding: 0;
  border: 0;
  background: transparent;
  color: var(--muted);
}
.order button:hover:not(:disabled) {
  color: var(--signal);
}
.order button:disabled {
  color: var(--rule);
}
.order button:first-child svg {
  transform: rotate(-90deg);
}
.order button:last-child svg {
  transform: rotate(90deg);
}
</style>
