<script setup lang="ts">
import { engine } from '../../services/engine'
import type { QuotaCard } from '../../types/engine'
import { useEngineAction, useEngineResource } from '../../shared/engine/resource'
import EngineStatus from '../../shared/engine/EngineStatus.vue'
import RingGauge from '../../shared/night/RingGauge.vue'

const { data, error, loading, reload, accept } = useEngineResource(() =>
  engine.get<QuotaCard[]>('atelier-chatgpt/usage/quotas'),
)
const { busy, failure, run, dismiss } = useEngineAction()
async function refresh(user?: string) {
  await run('refresh', async () => {
    accept(
      await engine.post<QuotaCard[]>(
        `atelier-chatgpt/usage/quotas/refresh${user ? `?provider=codex&user=${encodeURIComponent(user)}` : ''}`,
      ),
    )
  })
}
function resets(value?: string) {
  if (!value) return ''
  const ms = new Date(value).getTime() - Date.now()
  if (ms <= 0) return '即将重置'
  const hours = Math.floor(ms / 3.6e6)
  const minutes = Math.floor((ms % 3.6e6) / 6e4)
  if (hours >= 24) return `${Math.floor(hours / 24)} 天 ${hours % 24} 小时后重置`
  return hours ? `${hours} 小时 ${minutes} 分后重置` : `${minutes} 分后重置`
}
const tone = (used: number) =>
  used >= 90 ? 'var(--negative)' : used >= 70 ? 'var(--caution)' : 'var(--signal)'
</script>

<template>
  <section class="n-panel quotas" data-corner="tl">
    <header class="head">
      <p class="n-label">QUOTA · ChatGPT 额度</p>
      <button type="button" class="n-btn small" :disabled="!!busy || loading" @click="refresh()">
        {{ busy ? '刷新中…' : '刷新额度' }}
      </button>
    </header>
    <EngineStatus
      :loading="loading"
      :error="error"
      :failure="failure"
      @retry="reload"
      @dismiss="dismiss"
    />
    <ul v-if="data?.length" class="cards">
      <li v-for="card in data" :key="card.user">
        <p class="who">
          <b>{{ card.user || 'ChatGPT' }}</b>
          <span v-if="card.plan" class="n-tag">{{ card.plan }}</span>
        </p>
        <p v-if="card.error" class="n-note caution">
          <span>读取失败：{{ card.error }}</span>
        </p>
        <div v-else class="windows">
          <div v-for="window in card.windows ?? []" :key="window.name" class="window">
            <RingGauge
              :value="window.unlimited ? 0 : window.used / 100"
              :color="tone(window.used)"
              :size="64"
            />
            <span>
              <b>{{ window.name }}</b>
              <span class="n-num">{{
                window.unlimited ? '不限量' : (window.display ?? `已用 ${Math.round(window.used)}%`)
              }}</span>
              <small>{{ resets(window.resetsAt) }}</small>
            </span>
          </div>
        </div>
      </li>
    </ul>
    <p v-else-if="data" class="n-help">
      还没有读到 ChatGPT 账号的额度。在「账号」页登录后，这里会显示各时段的剩余额度。
    </p>
  </section>
</template>

<style scoped>
.quotas {
  padding: 16px;
}
.head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  margin-bottom: 12px;
}
.cards {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(300px, 1fr));
  gap: 12px;
  margin: 0;
  padding: 0;
  list-style: none;
}
.cards > li {
  padding: 12px;
  border: 1px solid var(--hairline);
  background: var(--inset);
}
.who {
  display: flex;
  align-items: center;
  gap: 8px;
  margin: 0 0 10px;
  overflow-wrap: anywhere;
}
.windows {
  display: flex;
  flex-wrap: wrap;
  gap: 16px;
}
.window {
  display: flex;
  align-items: center;
  gap: 10px;
}
.window > span {
  display: flex;
  flex-direction: column;
  gap: 2px;
  font-size: 12px;
}
.window small {
  color: var(--muted);
  font-size: 11px;
}
</style>
