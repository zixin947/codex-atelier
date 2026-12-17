<script setup lang="ts">
import { computed, watch } from 'vue'
import { engine } from '../../services/engine'
import type { TuneAdvice, TuneState } from '../../types/engine'
import { useEngineResource } from '../../shared/engine/resource'
import EngineStatus from '../../shared/engine/EngineStatus.vue'
import { tokens, type Period } from './format'

const props = defineProps<{ period: Period }>()
const days = computed(() => (props.period === 'today' ? 1 : props.period === '30d' ? 30 : 7))
const { data, error, loading, reload } = useEngineResource(() =>
  engine.get<TuneState>(`atelier-chatgpt/tune?days=${days.value}`),
)
watch(days, () => void reload())
const sources: Record<string, string> = {
  settings: 'Codex 配置文件',
  env: '环境变量',
  long: '引擎的长对话设置',
}
const saving = (advice: TuneAdvice) =>
  advice.compact && advice.compact.cost
    ? Math.round((1 - advice.compact.low / advice.compact.cost) * 100)
    : 0
</script>

<template>
  <EngineStatus :loading="loading" :error="error" :empty="!data" @retry="reload" />
  <section v-if="data" class="n-panel tune" data-corner="tl">
    <header>
      <p class="n-label">TUNE · 为你调优</p>
      <p class="hint">
        用这段时间 Codex 自己的调用逐个设置重放：按你的用法，哪组设置花的 Token 最少。Token
        按厂商计费方式加权，一次缓存读取算十分之一。
      </p>
    </header>
    <template v-for="agent in data.agents ?? []" :key="agent.agent">
      <p class="n-label">CODEX · 分析了 {{ agent.calls }} 次调用</p>
      <ul class="advice">
        <li v-for="(advice, index) in agent.advice ?? []" :key="index">
          <template v-if="advice.knob === 'compact' && advice.compact">
            <h3>
              自动压缩阈值 <span class="n-num">{{ advice.compact.model }}</span>
            </h3>
            <p class="values n-num">
              <span>当前 {{ tokens(advice.compact.current) }}</span>
              <span class="arrow">→</span>
              <b>建议 {{ tokens(advice.compact.best) }}</b>
              <span class="muted">模型窗口 {{ tokens(advice.compact.window) }}</span>
            </p>
            <p v-if="saving(advice) > 0" class="gain">
              按这段时间的用法，加权 Token 约少 {{ saving(advice) }}%。
            </p>
            <p v-else class="muted">当前设置已经是这段时间里最省的。</p>
          </template>
          <template v-else>
            <h3 class="n-num">{{ advice.knob }}</h3>
            <p class="muted">当前值 {{ advice.setting.value || '未设置' }}</p>
          </template>
          <p class="muted small">
            来源：{{ sources[advice.setting.source ?? ''] ?? (advice.setting.source || '默认值') }}
            <template v-if="advice.setting.ours"> · 由引擎写入，可撤销</template>
            <template v-if="advice.setting.locked">
              · 被 {{ advice.setting.locked }} 覆盖，改设置不会生效</template
            >
          </p>
          <p v-if="advice.few" class="n-note"><span>调用次数偏少，建议仅供参考。</span></p>
        </li>
      </ul>
    </template>
    <p v-if="!data.agents?.some((a) => a.advice?.length)" class="n-empty">
      这段时间的调用太少，还算不出建议。
    </p>
    <p class="hint">
      应用或撤销建议会改写 Codex 配置，请在
      <RouterLink class="n-link" to="/gateway/console?view=usage&tab=context&scope=chatgpt"
        >引擎控制台</RouterLink
      >
      操作；那里也能查看每个 Agent 的提示词组成。
    </p>
  </section>
</template>

<style scoped>
.tune {
  display: flex;
  flex-direction: column;
  gap: 12px;
  padding: 16px;
}
.hint {
  margin: 6px 0 0;
  color: var(--muted);
  font-size: 12px;
}
.advice {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(320px, 1fr));
  gap: 12px;
  margin: 0;
  padding: 0;
  list-style: none;
}
.advice li {
  display: flex;
  flex-direction: column;
  gap: 6px;
  padding: 14px;
  border: 1px solid var(--hairline);
  border-left: 2px solid var(--signal);
  background: var(--inset);
}
h3 {
  margin: 0;
  font-size: 14px;
}
h3 .n-num {
  margin-left: 6px;
  color: var(--muted);
  font-size: 12px;
  font-weight: 400;
}
p {
  margin: 0;
}
.values {
  display: flex;
  flex-wrap: wrap;
  align-items: baseline;
  gap: 8px;
  font-size: 13px;
}
.values b {
  color: var(--signal);
}
.arrow {
  color: var(--muted);
}
.gain {
  color: var(--positive);
  font-size: 12px;
}
.muted {
  color: var(--muted);
  font-size: 12px;
}
.small {
  font-size: 11px;
}
</style>
