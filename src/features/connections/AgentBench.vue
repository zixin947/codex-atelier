<script setup lang="ts">
import { computed, ref } from 'vue'
import { engine } from '../../services/engine'
import type { AgentField, AgentsState, EngineAgent, FileChange } from '../../types/engine'
import { useEngineAction } from '../../shared/engine/resource'
import EngineStatus from '../../shared/engine/EngineStatus.vue'
import Modal from '../../shared/components/Modal.vue'
import FileChanges from './FileChanges.vue'
import { driftNames, editableFields, effortNames, fieldNames } from './agentFields'

const props = defineProps<{ agent: EngineAgent }>()
const emit = defineEmits<{ changed: [state: AgentsState]; reload: [] }>()
const { busy, notice, failure, run, dismiss } = useEngineAction()

const fields = computed(() => editableFields(props.agent))
const asking = ref<'connect' | 'disconnect' | 'restart' | null>(null)
const preview = ref<{ changes: FileChange[]; revision?: string; error?: string } | null>(null)
const encoded = computed(() => encodeURIComponent(props.agent.id))

function optionLabel(field: AgentField, value: string) {
  const option = field.options?.find((item) => item.value === value)
  if (field.key.includes('effort')) return effortNames[value] ?? value
  return option?.label && option.label !== value ? `${option.label}（${value}）` : value
}
function grouped(field: AgentField) {
  const groups = new Map<string, NonNullable<AgentField['options']>>()
  for (const option of field.options ?? []) {
    const name = option.group === 'Routing groups' ? '路由组' : (option.group ?? '')
    groups.set(name, [...(groups.get(name) ?? []), option])
  }
  return [...groups]
}
async function set(field: AgentField, value: string) {
  await run('set', async () => {
    emit(
      'changed',
      await engine.post<AgentsState>('set', { agent: props.agent.id, field: field.key, value }),
    )
    return `已把${fieldNames[field.key]}改为 ${optionLabel(field, value)}。`
  })
}
async function askDisconnect() {
  asking.value = 'disconnect'
  preview.value = null
  await run('preview', async () => {
    preview.value = await engine.get(`agents/preview/${encoded.value}`)
  })
}
async function connect() {
  const done = await run('connect', async () => {
    emit('changed', await engine.post<AgentsState>(`agents/connect/${encoded.value}`))
    return `${props.agent.name} 已接入本机网关。`
  })
  if (done) asking.value = null
}
async function disconnect() {
  const done = await run('disconnect', async () => {
    emit('changed', await engine.post<AgentsState>(`agents/disconnect/${encoded.value}`))
    return `${props.agent.name} 已断开，引擎已撤回接入时写入的模型与请求地址。`
  })
  if (done) asking.value = null
}
async function restart() {
  const done = await run('restart', async () => {
    emit('changed', await engine.post<AgentsState>(`agents/restart/${encoded.value}`))
    return `${props.agent.name} 已重新打开。`
  })
  if (done) asking.value = null
}
async function drift(action: 'reapply' | 'keep') {
  await run(action, async () => {
    emit('changed', await engine.post<AgentsState>(`agents/${action}/${encoded.value}`))
    return action === 'reapply' ? '已重新写入接入配置。' : '已保留当前配置，不再提示。'
  })
}
</script>

<template>
  <article class="n-panel raised n-bench" data-corner="tr">
    <header class="n-bench-head">
      <div class="title">
        <p class="n-label n-num">{{ agent.path }}</p>
        <h2>{{ agent.name }}</h2>
        <p class="sub">
          {{
            agent.wired
              ? agent.joined
                ? '已接入：引擎的模型与它自带的模型并存。'
                : '已接入：请求经过本机网关。'
              : agent.source
                ? `未接入，目前使用 ${agent.source}。`
                : '未接入，按它自己的配置直连上游。'
          }}
        </p>
      </div>
      <div class="actions">
        <button
          v-if="agent.appRestart || agent.appBack"
          type="button"
          class="n-btn small"
          :disabled="!!busy"
          @click="asking = 'restart'"
        >
          重启应用
        </button>
        <button
          type="button"
          role="switch"
          class="n-switch"
          :aria-checked="!!agent.wired"
          :disabled="!!busy || agent.cliMissing"
          @click="agent.wired ? askDisconnect() : (asking = 'connect')"
        >
          {{ agent.wired ? '已接入' : '未接入' }}<span class="n-switch-track"><i /></span>
        </button>
      </div>
    </header>

    <div class="n-bench-body">
      <EngineStatus :notice="notice" :failure="failure" @dismiss="dismiss" />
      <p v-if="agent.cliMissing" class="n-note caution">
        <span>找到了 {{ agent.name }} 的配置，但本机没有它的命令行程序，暂时不能接入。</span>
      </p>
      <div v-if="agent.drift" class="n-note caution drift">
        <span>{{ driftNames[agent.drift.kind] ?? `配置状态异常：${agent.drift.kind}` }}</span>
        <button type="button" class="n-link" :disabled="!!busy" @click="drift('reapply')">
          重新写入
        </button>
        <button type="button" class="n-link" :disabled="!!busy" @click="drift('keep')">
          保持现状
        </button>
      </div>
      <p v-if="agent.appRestart || agent.appBack" class="n-note caution">
        <span>{{ agent.name }} 的桌面应用在上次改动前就已打开，重启后才会读取新配置。</span>
      </p>
      <p v-if="agent.stale" class="n-note">
        <span>还有 {{ agent.stale }} 个旧进程按接入前的模型列表运行，重新打开后生效。</span>
      </p>

      <section class="n-section">
        <div class="n-section-head">
          <h3>模型选择</h3>
          <span v-if="agent.models" class="n-label">
            列表显示 {{ agent.models.shown }} / {{ agent.models.listed }}
          </span>
        </div>
        <p v-if="!agent.wired" class="n-help">接入之后才能从引擎的模型里挑选。</p>
        <div v-else-if="fields.length" class="fields">
          <label v-for="field in fields" :key="field.key" class="n-form-field">
            <span>{{ fieldNames[field.key] }}</span>
            <select
              class="n-select"
              :value="field.value"
              :disabled="!!busy"
              @change="set(field, ($event.target as HTMLSelectElement).value)"
            >
              <option
                v-if="!field.options?.some((o) => o.value === field.value)"
                :value="field.value"
              >
                {{ field.value ? `${field.value}（当前值）` : '未设置' }}
              </option>
              <template v-for="[name, options] in grouped(field)" :key="name">
                <optgroup v-if="name" :label="name">
                  <option v-for="option in options" :key="option.value" :value="option.value">
                    {{ optionLabel(field, option.value) }}
                  </option>
                </optgroup>
                <template v-else>
                  <option v-for="option in options" :key="option.value" :value="option.value">
                    {{ optionLabel(field, option.value) }}
                  </option>
                </template>
              </template>
            </select>
          </label>
        </div>
        <p v-else class="n-help">这个 Agent 没有可在这里切换的模型项。</p>
        <p class="n-help">
          登录方式、子代理、记忆等其他配置在
          <RouterLink class="n-link" :to="`/gateway/console?view=agents`">引擎控制台</RouterLink>
          修改。
        </p>
      </section>
    </div>
  </article>

  <Modal v-if="asking === 'connect'" :title="`接入 ${agent.name}`" @close="asking = null">
    <p>
      引擎会改写 <span class="n-num">{{ agent.path }}</span
      >：把请求地址指向本机网关，并写入引擎的模型列表与访问凭据。
    </p>
    <p class="muted">
      改写前的原值由引擎记录，断开时撤回；能演算时会先列出要恢复的改动。已打开的
      {{ agent.name }} 需要重新打开才会读取新配置。
    </p>
    <EngineStatus :failure="failure" @dismiss="dismiss" />
    <div class="modal-actions">
      <button type="button" class="n-btn quiet" @click="asking = null">取消</button>
      <button type="button" class="n-btn light" :disabled="!!busy" @click="connect">
        {{ busy === 'connect' ? '接入中…' : '接入' }}
      </button>
    </div>
  </Modal>

  <Modal v-if="asking === 'disconnect'" :title="`断开 ${agent.name}`" @close="asking = null">
    <p>断开后引擎撤回它写入 {{ agent.name }} 配置的内容。</p>
    <p v-if="busy === 'preview'" class="muted" role="status">正在演算改动…</p>
    <FileChanges v-else-if="preview?.changes?.length" :changes="preview.changes" />
    <p v-else-if="preview" class="n-note">
      <span>{{
        preview.error
          ? '引擎这次无法预先演算改动。断开时它仍会移除写入的地址、密钥与模型，并恢复接入前的设置。'
          : '没有需要恢复的内容。'
      }}</span>
    </p>
    <EngineStatus :failure="failure" @dismiss="dismiss" />
    <div class="modal-actions">
      <button type="button" class="n-btn quiet" @click="asking = null">取消</button>
      <button
        type="button"
        class="n-btn caution"
        :disabled="!!busy || !preview"
        @click="disconnect"
      >
        {{ busy === 'disconnect' ? '断开中…' : '断开并恢复' }}
      </button>
    </div>
  </Modal>

  <Modal v-if="asking === 'restart'" :title="`重启 ${agent.name}`" @close="asking = null">
    <p>
      引擎会像按 ⌘Q 一样请
      {{ agent.name }}
      退出，再重新打开。应用若弹出询问（例如有未保存的内容），会停在那里等你处理，不会强制关闭。
    </p>
    <EngineStatus :failure="failure" @dismiss="dismiss" />
    <div class="modal-actions">
      <button type="button" class="n-btn quiet" @click="asking = null">取消</button>
      <button type="button" class="n-btn light" :disabled="!!busy" @click="restart">
        {{ busy === 'restart' ? '重启中…' : '重启' }}
      </button>
    </div>
  </Modal>
</template>

<style scoped>
.fields {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(240px, 1fr));
  gap: 14px 16px;
}
.drift {
  flex-wrap: wrap;
}
</style>
