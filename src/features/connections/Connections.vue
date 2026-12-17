<script setup lang="ts">
import { computed } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { engine } from '../../services/engine'
import type { AgentsState, EngineAgent } from '../../types/engine'
import { useEngineAction, useEngineResource } from '../../shared/engine/resource'
import EngineStatus from '../../shared/engine/EngineStatus.vue'
import PageHeader from '../../shared/night/PageHeader.vue'
import Readouts, { type Readout } from '../../shared/night/Readouts.vue'
import Monogram from '../../shared/night/Monogram.vue'
import AgentBench from './AgentBench.vue'

const route = useRoute()
const router = useRouter()
const { data, error, loading, reload, accept } = useEngineResource(() =>
  engine.get<AgentsState>('state'),
)
const { busy, notice, failure, run, dismiss } = useEngineAction()
const agents = computed(() => data.value?.agents ?? [])
const selected = computed(
  () => agents.value.find((agent) => agent.id === route.query.id) ?? agents.value[0] ?? null,
)
const readouts = computed<Readout[]>(() => {
  const wired = agents.value.filter((agent) => agent.wired).length
  const drift = agents.value.filter((agent) => agent.drift).length
  const restart = agents.value.filter((agent) => agent.appRestart || agent.appBack).length
  return [
    { label: 'DETECTED · 已发现', value: String(agents.value.length), hint: '本机安装的 Agent' },
    { label: 'WIRED · 已接入', value: String(wired), tone: 'signal', hint: '请求经过本机网关' },
    {
      label: 'DRIFT · 配置偏移',
      value: String(drift),
      tone: drift ? 'caution' : undefined,
      hint: drift ? '配置与引擎写入的不一致' : '接入配置均有效',
    },
    {
      label: 'RESTART · 待重启',
      value: String(restart),
      tone: restart ? 'caution' : undefined,
      hint: restart ? '应用仍在使用旧配置' : '无需重启',
    },
  ]
})
function state(agent: EngineAgent) {
  if (agent.cliMissing) return { text: '未安装命令行', tone: 'muted' }
  if (agent.drift) return { text: '配置偏移', tone: 'caution' }
  if (agent.wired) return { text: agent.joined ? '已接入·并存' : '已接入', tone: 'signal' }
  return { text: '未接入', tone: 'muted' }
}
async function rescan() {
  await run('rescan', async () => {
    accept(await engine.post<AgentsState>('agents/rescan'))
    return '已重新扫描本机 Agent。'
  })
}
</script>

<template>
  <section class="n-page connections">
    <PageHeader
      sector="03"
      path="ROUTING / AGENT WIRING"
      title="模型与连接"
      en="CONNECTIONS"
      description="选择本机 Agent 走哪个模型。接入会改写该 Agent 自己的配置文件，断开时恢复原值。"
    >
      <button v-if="data" type="button" class="n-btn" :disabled="!!busy" @click="rescan">
        {{ busy === 'rescan' ? '扫描中…' : '重新扫描' }}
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
        <nav class="n-panel n-rack" aria-label="Agent 列表">
          <div class="n-rack-head">
            <p class="n-label">AGENTS · {{ agents.length }}</p>
          </div>
          <ul v-if="agents.length" class="n-rack-list">
            <li v-for="agent in agents" :key="agent.id">
              <button
                type="button"
                class="n-rack-row"
                :aria-current="selected?.id === agent.id"
                @click="router.replace({ path: '/connections', query: { id: agent.id } })"
              >
                <Monogram :name="agent.name" :tone="agent.wired ? 'signal' : undefined" />
                <span>
                  <span class="name">{{ agent.name }}</span>
                  <span class="sub n-num">{{ agent.path }}</span>
                </span>
                <span class="tail" :class="state(agent).tone">{{ state(agent).text }}</span>
              </button>
            </li>
          </ul>
          <p v-else class="n-empty">本机没有发现受支持的 Agent。</p>
        </nav>
        <AgentBench
          v-if="selected"
          :key="selected.id"
          :agent="selected"
          @changed="accept"
          @reload="reload"
        />
      </div>
    </template>
  </section>
</template>

<style scoped>
.tail.signal {
  color: var(--signal);
}
.tail.caution {
  color: var(--caution);
}
</style>
