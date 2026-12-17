<script setup lang="ts">
/* 一个 Agent 一行：状态、主模型、推理强度和接入开关都在行内，其余设置在行下展开。
   写入 Agent 配置的操作（接入、未接入时选模型、断开）都先确认；已接入时改模型直接生效。 */
import { computed, ref } from 'vue'
import { engine } from '../../services/engine'
import type { AgentCli, AgentField, AgentsState, EngineAgent, FileChange } from '../../types/engine'
import { useEngineAction } from '../../shared/engine/resource'
import EngineStatus from '../../shared/engine/EngineStatus.vue'
import Modal from '../../shared/components/Modal.vue'
import Monogram from '../../shared/night/Monogram.vue'
import FileChanges from './FileChanges.vue'
import ConnectDialog from './ConnectDialog.vue'
import { driftNames, effortNames, fieldNames, rowFields, statusLine } from './agentFields'

const props = defineProps<{ agent: EngineAgent; cli?: AgentCli; open: boolean; hidden: boolean }>()
const emit = defineEmits<{
  changed: [state: AgentsState]
  toggle: []
  arrange: [hide: boolean]
  /* 接入或断开后这一行会换到另一组重新渲染，提示交给页面显示。 */
  said: [message: string]
}>()
const { busy, notice, failure, run, dismiss } = useEngineAction()

const fields = computed(() => rowFields(props.agent))
const status = computed(() => statusLine(props.agent))
const version = computed(() =>
  props.cli?.version ? props.cli.version : props.cli?.app ? `App ${props.cli.app}` : '',
)
const encoded = computed(() => encodeURIComponent(props.agent.id))
const connecting = ref<{ field: AgentField; value: string } | null | false>(false)
const asking = ref<'disconnect' | 'restart' | null>(null)
const preview = ref<{ changes: FileChange[]; error?: string } | null>(null)
/* 取消接入时把下拉框拨回原值：换 key 让它按当前配置重新渲染。 */
const resetKey = ref(0)

function optionLabel(field: AgentField, value: string) {
  if (!value) return field.key.includes('effort') ? '默认' : '用它自己的设置'
  if (field.key.includes('effort')) return effortNames[value] ?? value
  const option = field.options?.find((item) => item.value === value)
  return option?.label ?? value
}
function grouped(field: AgentField) {
  const groups = new Map<string, NonNullable<AgentField['options']>>()
  for (const option of field.options ?? []) {
    const name = option.group === 'Routing groups' ? '路由组' : (option.group ?? '')
    groups.set(name, [...(groups.get(name) ?? []), option])
  }
  return [...groups]
}
const known = (field: AgentField) => field.options?.some((option) => option.value === field.value)

async function choose(field: AgentField, value: string) {
  if (!props.agent.wired) {
    connecting.value = { field, value }
    return
  }
  await run('set', async () => {
    emit(
      'changed',
      await engine.post<AgentsState>('set', { agent: props.agent.id, field: field.key, value }),
    )
    return `已把${fieldNames[field.key]}改为 ${optionLabel(field, value)}。`
  })
}
function connected(state: AgentsState, message: string) {
  connecting.value = false
  emit('changed', state)
  emit('said', message)
}
function cancelConnect() {
  connecting.value = false
  resetKey.value++
}
function flip() {
  if (props.agent.wired) void askDisconnect()
  else connecting.value = null
}
async function askDisconnect() {
  asking.value = 'disconnect'
  preview.value = null
  await run('preview', async () => {
    preview.value = await engine.get(`agents/preview/${encoded.value}`)
  })
}
async function disconnect() {
  const done = await run('disconnect', async () => {
    emit('changed', await engine.post<AgentsState>(`agents/disconnect/${encoded.value}`))
  })
  if (!done) return
  asking.value = null
  emit('said', `${props.agent.name} 已断开，引擎已撤回接入时写入的模型与请求地址。`)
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
  <li class="agent" :class="{ open, wired: agent.wired }">
    <div class="row">
      <Monogram :name="agent.name" :tone="agent.wired ? 'signal' : undefined" />
      <div class="who">
        <p class="name">
          <span class="title">{{ agent.name }}</span>
          <span v-if="version" class="ver n-num">{{ version }}</span>
          <span v-if="cli?.offPath" class="flag">不在终端的 PATH 里</span>
        </p>
        <p class="state" :class="status.tone">
          <i aria-hidden="true" />
          <span>{{ status.text }}</span>
        </p>
      </div>

      <label v-if="fields.main" class="pick main">
        <span class="sr-only">{{ agent.name }} 的主模型</span>
        <select
          :key="resetKey"
          class="n-select"
          :value="fields.main.value"
          :disabled="!!busy || agent.cliMissing"
          @change="choose(fields.main, ($event.target as HTMLSelectElement).value)"
        >
          <option v-if="!known(fields.main)" :value="fields.main.value">
            {{ optionLabel(fields.main, fields.main.value) }}
          </option>
          <template v-for="[name, options] in grouped(fields.main)" :key="name">
            <optgroup v-if="name" :label="name">
              <option v-for="option in options" :key="option.value" :value="option.value">
                {{ option.label ?? option.value }}
              </option>
            </optgroup>
            <template v-else>
              <option v-for="option in options" :key="option.value" :value="option.value">
                {{ option.label ?? option.value }}
              </option>
            </template>
          </template>
        </select>
      </label>
      <span v-else class="pick main none">没有可在这里选的模型</span>

      <label v-if="fields.effort" class="pick side">
        <span class="sr-only">{{ agent.name }} 的推理强度</span>
        <select
          class="n-select"
          :value="fields.effort.value"
          :disabled="!!busy"
          @change="choose(fields.effort, ($event.target as HTMLSelectElement).value)"
        >
          <option v-if="!known(fields.effort)" :value="fields.effort.value">
            {{ optionLabel(fields.effort, fields.effort.value) }}
          </option>
          <option v-for="option in fields.effort.options" :key="option.value" :value="option.value">
            {{ optionLabel(fields.effort, option.value) }}
          </option>
        </select>
      </label>
      <span v-else class="pick side" aria-hidden="true" />

      <button
        type="button"
        class="more"
        :aria-expanded="open"
        :aria-label="`${open ? '收起' : '展开'} ${agent.name} 的详情`"
        @click="emit('toggle')"
      >
        {{ open ? '收起' : '详情' }}<span class="chev" aria-hidden="true" />
      </button>
      <button
        type="button"
        role="switch"
        class="n-switch"
        :aria-checked="!!agent.wired"
        :aria-label="`接入 ${agent.name}`"
        :disabled="!!busy || agent.cliMissing"
        @click="flip"
      >
        <span class="n-switch-track"><i /></span>
      </button>
    </div>

    <div v-if="notice || failure" class="feedback">
      <EngineStatus :notice="notice" :failure="failure" @dismiss="dismiss" />
    </div>

    <div v-if="open" class="detail">
      <div v-if="agent.drift" class="n-note caution">
        <span>{{ driftNames[agent.drift.kind] ?? `配置状态异常：${agent.drift.kind}` }}</span>
        <button type="button" class="n-link" :disabled="!!busy" @click="drift('reapply')">
          重新写入
        </button>
        <button type="button" class="n-link" :disabled="!!busy" @click="drift('keep')">
          保持现状
        </button>
      </div>
      <div v-if="agent.appRestart || agent.appBack" class="n-note caution">
        <span>{{ agent.name }} 的桌面应用在上次改动前就已打开，重启后才会读取新配置。</span>
        <button type="button" class="n-link" :disabled="!!busy" @click="asking = 'restart'">
          重启应用
        </button>
      </div>
      <p v-if="agent.stale" class="n-note">
        <span
          >还有 {{ agent.stale }} 个运行中的
          {{ agent.name }} 按接入前的模型列表工作：终端里启动的退出后重新启动；桌面应用用 ⌘Q
          退出后再打开。</span
        >
      </p>
      <p v-if="agent.cliMissing" class="n-note">
        <span
          >找到了 {{ agent.name }} 的配置，但本机没有它的命令行程序，安装后点「重新扫描」。</span
        >
      </p>

      <dl class="facts">
        <div>
          <dt class="n-label">配置文件</dt>
          <dd class="n-num">{{ agent.path }}</dd>
        </div>
        <div v-if="agent.models?.by?.length">
          <dt class="n-label">模型列表</dt>
          <dd class="sources">
            <span v-for="source in agent.models.by" :key="source.name" class="n-tag">
              {{ source.name === 'Routing groups' ? '路由组' : source.name }}
              <b class="n-num">{{ source.n }}</b>
            </span>
            <span class="n-label n-num"
              >列表显示 {{ agent.models.shown }} / {{ agent.models.listed }}</span
            >
            <RouterLink class="n-link" to="/providers">管理供应商</RouterLink>
          </dd>
        </div>
      </dl>

      <div v-if="fields.rest.length" class="settings">
        <p v-if="!agent.wired" class="n-help">接入之后才能调整这些设置。</p>
        <label v-for="field in fields.rest" :key="field.key" class="setting">
          <span class="label">{{ fieldNames[field.key] }}</span>
          <select
            class="n-select"
            :value="field.value"
            :disabled="!!busy || !agent.wired"
            @change="choose(field, ($event.target as HTMLSelectElement).value)"
          >
            <option v-if="!known(field)" :value="field.value">
              {{ optionLabel(field, field.value) }}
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

      <footer class="detail-foot">
        <RouterLink class="n-link" to="/gateway/console?view=agents">
          登录方式、子代理、记忆等在引擎控制台修改
        </RouterLink>
        <span class="grow" />
        <button
          type="button"
          class="n-btn small quiet"
          :disabled="!!busy"
          @click="emit('arrange', !hidden)"
        >
          {{ hidden ? '取消隐藏' : '从列表隐藏' }}
        </button>
        <button
          v-if="agent.wired"
          type="button"
          class="n-btn small caution"
          :disabled="!!busy"
          @click="askDisconnect"
        >
          断开并还原
        </button>
      </footer>
    </div>

    <ConnectDialog
      v-if="connecting !== false"
      :agent="agent"
      :pick="connecting"
      @done="connected"
      @close="cancelConnect"
    />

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
  </li>
</template>

<style scoped>
.agent + .agent {
  border-top: 1px solid var(--hairline);
}
.row {
  display: grid;
  grid-template-columns: 32px minmax(0, 1.3fr) minmax(150px, 1.1fr) minmax(96px, 0.5fr) 56px 44px;
  gap: 14px;
  align-items: center;
  min-height: 64px;
  padding: 10px 16px;
}
.agent.open > .row {
  background: var(--surface);
}
.who {
  min-width: 0;
}
.name {
  display: flex;
  flex-wrap: wrap;
  align-items: baseline;
  gap: 4px 8px;
  margin: 0;
}
.title {
  color: var(--ink);
  font-size: 14px;
  font-weight: 600;
}
.ver,
.flag {
  color: var(--muted);
  font-size: 11px;
}
.flag {
  color: var(--caution);
}
.state {
  display: flex;
  align-items: center;
  gap: 6px;
  margin: 3px 0 0;
  color: var(--muted);
  font-size: 12px;
}
.state > span {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.state i {
  flex-shrink: 0;
  width: 6px;
  height: 6px;
  background: currentColor;
}
.state.signal {
  color: var(--signal);
}
.state.caution {
  color: var(--caution);
}
.pick {
  min-width: 0;
}
.pick select {
  width: 100%;
  height: 32px;
  font-size: 12px;
}
.row > .n-switch {
  justify-self: end;
}
.pick.none {
  color: var(--muted);
  font-size: 12px;
}
.more {
  justify-self: start;
  display: inline-flex;
  align-items: center;
  gap: 6px;
  height: 32px;
  padding: 0 6px;
  border: 0;
  background: transparent;
  color: var(--muted);
  font-size: 12px;
  white-space: nowrap;
}
.more:hover {
  color: var(--ink);
}
.more:focus-visible {
  outline: 2px solid var(--focus);
  outline-offset: 2px;
}
.chev {
  width: 6px;
  height: 6px;
  border-right: 1.5px solid currentColor;
  border-bottom: 1.5px solid currentColor;
  transform: translateY(-2px) rotate(45deg);
  transition: transform var(--motion-fast) var(--ease);
}
.agent.open .chev {
  transform: translateY(1px) rotate(-135deg);
}
.feedback {
  padding: 0 16px 10px 62px;
}
.detail {
  display: grid;
  gap: 14px;
  padding: 4px 16px 16px 62px;
  background: var(--surface);
  border-top: 1px dashed var(--hairline);
}
.detail > .n-note {
  margin-top: 10px;
}
.detail > .n-note + .n-note {
  margin-top: 0;
}
.facts {
  display: grid;
  gap: 10px;
  margin: 10px 0 0;
}
.facts > div {
  display: grid;
  grid-template-columns: 96px minmax(0, 1fr);
  gap: 12px;
  align-items: baseline;
}
.facts dd {
  margin: 0;
  min-width: 0;
  overflow-wrap: anywhere;
  color: var(--ink);
  font-size: 12px;
}
.sources {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 6px 8px;
}
.sources .n-tag b {
  color: var(--muted);
  font-weight: 400;
}
.settings {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(260px, 1fr));
  gap: 10px 16px;
}
.settings > .n-help {
  grid-column: 1 / -1;
  margin: 0;
}
.setting {
  display: grid;
  grid-template-columns: 96px minmax(0, 1fr);
  gap: 12px;
  align-items: center;
}
.setting .label {
  color: var(--muted);
  font-size: 12px;
}
.setting select {
  height: 32px;
  font-size: 12px;
}
.detail-foot {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px 10px;
  padding-top: 12px;
  border-top: 1px solid var(--hairline);
}
.detail-foot .grow {
  flex: 1;
}
.sr-only {
  position: absolute;
  width: 1px;
  height: 1px;
  overflow: hidden;
  clip: rect(0 0 0 0);
  white-space: nowrap;
}
</style>
