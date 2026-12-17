<script setup lang="ts">
/* 模型与连接：Agent 列表就是页面主体。在用的排最前，其余可接入的直接列出，
   暂不能接入（本机没有命令行）的和手动隐藏的折叠；还没有接入时列表上方给一行提示。 */
import { computed, onUnmounted, ref, watch } from 'vue'
import { engine } from '../../services/engine'
import type { AgentArrangement, AgentCliState, AgentsState, EngineAgent } from '../../types/engine'
import { useEngineAction, useEngineResource } from '../../shared/engine/resource'
import EngineStatus from '../../shared/engine/EngineStatus.vue'
import PageHeader from '../../shared/night/PageHeader.vue'
import AgentRow from './AgentRow.vue'
import AgentInstalls from './AgentInstalls.vue'
import StartHint from './StartHint.vue'
import ManageAgents from './ManageAgents.vue'
import { arrangeAgents } from './agentFields'

const GUIDE_KEY = 'atelier.connections.guide-hidden'
const { data, error, loading, reload, accept } = useEngineResource(() =>
  engine.get<AgentsState>('state'),
)
/* 版本号只是补充信息：读不到就不显示，不影响列表。引擎查得慢时标记 pending，隔几秒再读，最多三次。 */
const { data: cli, reload: reloadCli } = useEngineResource(() =>
  engine.get<AgentCliState>('agents/cli'),
)
let cliTries = 0
let cliTimer: ReturnType<typeof setTimeout> | undefined
watch(cli, (value) => {
  if (value?.pending && cliTries < 3) {
    cliTries++
    cliTimer = setTimeout(() => void reloadCli(), 4000)
  }
})
onUnmounted(() => clearTimeout(cliTimer))
const { busy, notice, failure, run, dismiss } = useEngineAction()

const agents = computed(() => data.value?.agents ?? [])
const arrangement = computed(() => data.value?.settings ?? {})
const groups = computed(() => arrangeAgents(agents.value, arrangement.value))
const hiddenIds = computed(() => arrangement.value.agentsHidden ?? [])
const guideHidden = ref(localStorage.getItem(GUIDE_KEY) === '1')
const showGuide = computed(() => groups.value.guiding && !guideHidden.value)
const missingOpen = ref(false)
const hiddenOpen = ref(false)
const openId = ref<string | null>(null)
const managing = ref(false)

const summary = computed(() => {
  const wired = agents.value.filter((agent) => agent.wired).length
  const waiting = agents.value.filter(
    (agent) => agent.wired && (agent.stale || agent.appRestart || agent.appBack),
  ).length
  return [
    `${agents.value.length} 个 Agent`,
    `已接入 ${wired}`,
    waiting ? `${waiting} 个待重开` : '',
  ].filter(Boolean)
})
function toggle(id: string) {
  openId.value = openId.value === id ? null : id
}
function dismissGuide() {
  localStorage.setItem(GUIDE_KEY, '1')
  guideHidden.value = true
}
function said(message: string) {
  notice.value = message
}
async function rescan() {
  await run('rescan', async () => {
    accept(await engine.post<AgentsState>('agents/rescan'))
    return '已重新扫描本机 Agent。'
  })
}
async function saveHidden(hidden: string[], message?: string) {
  const current = arrangement.value
  return run('arrange', async () => {
    const saved = await engine.post<AgentArrangement>('agents/arrange', {
      order: current.agentOrder ?? [],
      hidden,
      shown: current.agentsShown ?? [],
    })
    if (data.value)
      accept({
        ...data.value,
        settings: {
          ...current,
          agentOrder: saved.agentOrder ?? [],
          agentsHidden: saved.agentsHidden ?? [],
          agentsShown: saved.agentsShown ?? [],
        },
      })
    return message ?? '已更新列表。'
  })
}
function arrange(agent: EngineAgent, hide: boolean) {
  const next = hide
    ? [...hiddenIds.value, agent.id]
    : hiddenIds.value.filter((id) => id !== agent.id)
  void saveHidden(next, hide ? `已把 ${agent.name} 移到「已隐藏」。` : `${agent.name} 已回到列表。`)
}
async function manage(hidden: string[]) {
  if (await saveHidden(hidden)) managing.value = false
}
</script>

<template>
  <section class="n-page connections">
    <PageHeader
      sector="03"
      path="ROUTING / AGENT WIRING"
      title="模型与连接"
      en="CONNECTIONS"
      description="打开「接入」后，引擎里的模型会出现在该 Agent 的模型列表里，也可以在这里直接为它选模型。改动写入 Agent 自己的配置文件，断开时恢复原值。"
    >
      <template v-if="data">
        <button type="button" class="n-btn" :disabled="!!busy" @click="managing = true">
          管理
        </button>
        <button type="button" class="n-btn" :disabled="!!busy" @click="rescan">
          {{ busy === 'rescan' ? '扫描中…' : '重新扫描' }}
        </button>
      </template>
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
      <p class="summary n-label">
        <span v-for="item in summary" :key="item">{{ item }}</span>
      </p>

      <StartHint
        v-if="showGuide"
        :agents="groups.all"
        :served="data.served"
        @dismiss="dismissGuide"
      />

      <div v-if="agents.length" class="n-panel roster" data-corner="tl">
        <div class="roster-head n-label" aria-hidden="true">
          <span>AGENT</span><span>主模型</span><span>推理强度</span><span>接入</span>
        </div>
        <template v-if="groups.used.length">
          <p class="cap n-label">已接入 · {{ groups.used.length }}</p>
          <ul class="rows">
            <AgentRow
              v-for="agent in groups.used"
              :key="agent.id"
              :agent="agent"
              :cli="cli?.agents[agent.id]"
              :open="openId === agent.id"
              :hidden="false"
              @toggle="toggle(agent.id)"
              @changed="accept"
              @arrange="arrange(agent, $event)"
              @said="said"
            />
          </ul>
        </template>
        <template v-if="groups.ready.length">
          <p class="cap n-label">未接入 · {{ groups.ready.length }}</p>
          <ul class="rows">
            <AgentRow
              v-for="agent in groups.ready"
              :key="agent.id"
              :agent="agent"
              :cli="cli?.agents[agent.id]"
              :open="openId === agent.id"
              :hidden="false"
              @toggle="toggle(agent.id)"
              @changed="accept"
              @arrange="arrange(agent, $event)"
              @said="said"
            />
          </ul>
        </template>

        <template v-if="groups.missing.length">
          <button
            type="button"
            class="fold"
            :aria-expanded="missingOpen"
            @click="missingOpen = !missingOpen"
          >
            <span>暂不能接入 · {{ groups.missing.length }}<small>本机没有它们的命令行</small></span
            ><span class="chev" aria-hidden="true" />
          </button>
          <ul v-if="missingOpen" class="rows">
            <AgentRow
              v-for="agent in groups.missing"
              :key="agent.id"
              :agent="agent"
              :cli="cli?.agents[agent.id]"
              :open="openId === agent.id"
              :hidden="false"
              @toggle="toggle(agent.id)"
              @changed="accept"
              @arrange="arrange(agent, $event)"
              @said="said"
            />
          </ul>
        </template>

        <template v-if="groups.hidden.length">
          <button
            type="button"
            class="fold"
            :aria-expanded="hiddenOpen"
            @click="hiddenOpen = !hiddenOpen"
          >
            <span>已隐藏 · {{ groups.hidden.length }}</span
            ><span class="chev" aria-hidden="true" />
          </button>
          <ul v-if="hiddenOpen" class="rows">
            <AgentRow
              v-for="agent in groups.hidden"
              :key="agent.id"
              :agent="agent"
              :cli="cli?.agents[agent.id]"
              :open="openId === agent.id"
              :hidden="true"
              @toggle="toggle(agent.id)"
              @changed="accept"
              @arrange="arrange(agent, $event)"
              @said="said"
            />
          </ul>
        </template>
      </div>
      <p v-else class="n-empty">本机没有发现受支持的 Agent。</p>

      <AgentInstalls />
    </template>

    <ManageAgents
      v-if="managing"
      :agents="groups.all"
      :hidden="hiddenIds"
      :saving="busy === 'arrange'"
      @save="manage"
      @close="managing = false"
    />
  </section>
</template>

<style scoped>
.summary {
  display: flex;
  flex-wrap: wrap;
  gap: 6px 18px;
}
.summary span + span::before {
  content: '·';
  margin-right: 18px;
  color: var(--rule);
}
.roster {
  padding: 0;
}
.roster-head {
  display: grid;
  grid-template-columns: 32px minmax(0, 1.3fr) minmax(150px, 1.1fr) minmax(96px, 0.5fr) 56px 44px;
  gap: 14px;
  padding: 10px 16px;
  border-bottom: 1px solid var(--hairline);
}
.roster-head > span:first-child {
  grid-column: 1 / 3;
}
.roster-head > span:last-child {
  grid-column: 6;
  text-align: right;
}
.rows {
  margin: 0;
  padding: 0;
  list-style: none;
}
.fold {
  display: flex;
  align-items: center;
  justify-content: flex-start;
  padding: 0 16px;
  gap: 8px;
  width: 100%;
  height: 40px;
  border: 0;
  border-top: 1px solid var(--hairline);
  background: transparent;
  color: var(--muted);
  font-size: 12px;
}
.fold:hover {
  color: var(--ink);
  background: var(--surface);
}
.fold:focus-visible {
  outline: 2px solid var(--focus);
  outline-offset: -2px;
}
.fold small {
  margin-left: 10px;
  font-size: 11px;
}
.chev {
  width: 6px;
  height: 6px;
  border-right: 1.5px solid currentColor;
  border-bottom: 1.5px solid currentColor;
  transform: translateY(-2px) rotate(45deg);
}
.fold[aria-expanded='true'] .chev {
  transform: translateY(1px) rotate(-135deg);
}
.cap {
  margin: 0;
  padding: 8px 16px;
  border-bottom: 1px solid var(--hairline);
  background: var(--inset);
}
.rows + .cap,
.rows + .fold {
  border-top: 1px solid var(--hairline);
}
</style>
