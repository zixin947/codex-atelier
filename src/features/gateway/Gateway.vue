<script setup lang="ts">
import { computed } from 'vue'
import { engine } from '../../services/engine'
import type { ProvidersState } from '../../types/engine'
import { useEngineAction, useEngineResource } from '../../shared/engine/resource'
import EngineStatus from '../../shared/engine/EngineStatus.vue'
import PageHeader from '../../shared/night/PageHeader.vue'
import Readouts, { type Readout } from '../../shared/night/Readouts.vue'
import GatewayEndpoints from './GatewayEndpoints.vue'
import CallerKeys from './CallerKeys.vue'
import RecentCalls from './RecentCalls.vue'

const { data, error, loading, reload } = useEngineResource(() =>
  engine.get<ProvidersState>('providers'),
)
const { busy, notice, failure, run, dismiss } = useEngineAction()
const gateway = computed(() => data.value?.gateway)
const calls = computed(() => gateway.value?.calls ?? [])
const readouts = computed<Readout[]>(() => {
  const g = gateway.value
  if (!g) return []
  const failed = calls.value.filter((call) => call.status >= 400 || call.error).length
  return [
    {
      label: 'STATE · 状态',
      value: g.paused ? '已暂停' : g.running ? '运行中' : '未运行',
      tone: g.running && !g.paused ? 'positive' : 'caution',
      hint: g.lan ? '局域网可访问' : '仅本机可访问',
    },
    {
      label: 'MODELS · 开放模型',
      value: String(g.models),
      hint: `含 ${g.groups?.length ?? 0} 个路由组`,
    },
    { label: 'CALLS · 最近调用', value: String(calls.value.length), hint: '引擎保留的最近记录' },
    {
      label: 'ERRORS · 失败',
      value: String(failed),
      tone: failed ? 'negative' : undefined,
      hint: failed ? '最近记录里返回错误的调用' : '最近记录全部成功',
    },
  ]
})
async function restart() {
  await run('restart', async () => {
    const reply = await engine.post<{ ok: boolean; error?: string }>('gateway/restart')
    if (!reply.ok) throw new Error(reply.error || '引擎没有完成重启。')
    await reload()
    return '网关已重启。'
  })
}
</script>

<template>
  <section class="n-page gateway">
    <PageHeader
      sector="07"
      path="ROUTING / LOCAL ENDPOINT"
      title="网关"
      en="GATEWAY"
      description="本机统一接入点：任何兼容 OpenAI、Anthropic 或 Gemini 协议的客户端都可以连到这里。"
    >
      <button v-if="data" type="button" class="n-btn" :disabled="!!busy" @click="restart">
        {{ busy === 'restart' ? '重启中…' : '重启网关' }}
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

    <template v-if="data && gateway">
      <Readouts :items="readouts" />
      <div class="grid">
        <GatewayEndpoints :gateway="gateway" :providers="data.providers" @changed="reload" />
        <CallerKeys />
      </div>
      <RecentCalls :calls="calls" :providers="data.providers" />
      <p class="n-statusbar">
        <span><i />数据来自本机引擎 · {{ gateway.url }}</span>
        <span>
          转发、限流、请求存档等更多设置在
          <RouterLink class="n-link" to="/gateway/console?view=gateway">引擎控制台</RouterLink>
        </span>
      </p>
    </template>
  </section>
</template>

<style scoped>
.grid {
  display: grid;
  grid-template-columns: minmax(0, 3fr) minmax(0, 2fr);
  align-items: start;
  gap: 16px;
}
@media (max-width: 1180px) {
  .grid {
    grid-template-columns: minmax(0, 1fr);
  }
}
</style>
