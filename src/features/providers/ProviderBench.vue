<script setup lang="ts">
import { computed, ref } from 'vue'
import { engine } from '../../services/engine'
import type { EngineProvider, ProvidersState, TestResult } from '../../types/engine'
import { useEngineAction } from '../../shared/engine/resource'
import EngineStatus from '../../shared/engine/EngineStatus.vue'
import Modal from '../../shared/components/Modal.vue'
import ProviderEndpoint from './ProviderEndpoint.vue'
import ProviderKeys from './ProviderKeys.vue'
import ProviderModels from './ProviderModels.vue'
import ProviderPolicy from './ProviderPolicy.vue'
import { protocolNames, protocolsOf, providerSaveBody, type ProviderChanges } from './draft'

const props = defineProps<{ provider: EngineProvider }>()
const emit = defineEmits<{ changed: [state: ProvidersState, id?: string]; reload: [] }>()
const { busy, notice, failure, run, dismiss } = useEngineAction()

const tabs = [
  { id: 'endpoint', label: '接口' },
  { id: 'keys', label: '密钥' },
  { id: 'models', label: '模型' },
  { id: 'policy', label: '调度' },
] as const
const tab = ref<(typeof tabs)[number]['id']>('endpoint')
const tests = ref<TestResult[] | null>(null)
const removing = ref(false)
const usedBy = computed(() => props.provider.agents.filter((agent) => agent.current))
const inGroups = computed(() => [...new Set(Object.values(props.provider.groups ?? {}).flat())])

async function send(name: string, path: string, body: object, said: string) {
  return run(name, async () => {
    emit('changed', await engine.post<ProvidersState>(path, body), props.provider.id)
    return said
  })
}
const save = (changes: ProviderChanges) =>
  run('save', async () => {
    const state = await engine.post<ProvidersState>(
      'provider/save',
      providerSaveBody(props.provider, changes),
    )
    emit('changed', state, changes.id ?? props.provider.id)
    return '已保存。'
  })

async function test() {
  tests.value = null
  await run('test', async () => {
    const reply = await engine.post<{ results: TestResult[] }>('provider/test', {
      id: props.provider.id,
    })
    tests.value = reply.results
    emit('reload')
  })
}
async function remove() {
  const done = await run('delete', async () => {
    emit(
      'changed',
      await engine.post<ProvidersState>('provider/delete', { id: props.provider.id }),
      '',
    )
  })
  if (done) removing.value = false
}
</script>

<template>
  <article class="n-panel raised n-bench" data-corner="tr">
    <header class="n-bench-head">
      <div class="title">
        <p class="n-label n-num">{{ provider.id }}</p>
        <h2>{{ provider.name }}</h2>
        <p class="sub">{{ protocolsOf(provider).join(' · ') || provider.account?.agentName }}</p>
      </div>
      <div class="actions">
        <button type="button" class="n-btn small" :disabled="!!busy || provider.off" @click="test">
          {{ busy === 'test' ? '测试中…' : '测试连接' }}
        </button>
        <button
          type="button"
          class="n-btn small"
          :disabled="!!busy"
          @click="
            send(
              'toggle',
              provider.off ? 'provider/on' : 'provider/off',
              { id: provider.id },
              provider.off ? '已启用。' : '已停用，密钥与设置保留。',
            )
          "
        >
          {{ provider.off ? '启用' : '停用' }}
        </button>
        <button
          type="button"
          class="n-btn small caution"
          :disabled="!!busy"
          @click="removing = true"
        >
          删除
        </button>
      </div>
    </header>

    <nav class="n-tabs" aria-label="供应商设置分区">
      <button
        v-for="item in tabs"
        :key="item.id"
        type="button"
        :aria-selected="tab === item.id"
        @click="tab = item.id"
      >
        {{ item.label }}
      </button>
    </nav>

    <div class="n-bench-body">
      <EngineStatus :notice="notice" :failure="failure" @dismiss="dismiss" />
      <ul v-if="tests" class="tests" aria-label="连接测试结果">
        <li v-for="(t, index) in tests" :key="index" :class="{ bad: !t.ok }">
          <span class="n-num">{{ protocolNames[t.protocol] ?? t.protocol }}</span>
          <span>{{ t.ok ? '可用' : t.error || `HTTP ${t.status}` }}</span>
          <span class="n-num">{{ t.ok ? `${t.ms} ms` : '' }}</span>
        </li>
        <li v-if="!tests.length"><span /><span>引擎没有返回测试结果。</span></li>
      </ul>

      <ProviderEndpoint v-if="tab === 'endpoint'" :provider="provider" :busy="busy" @save="save" />
      <ProviderKeys
        v-else-if="tab === 'keys'"
        :provider="provider"
        :busy="busy"
        @act="(name, body, said) => send(name, `keys/${name}`, body, said)"
      />
      <ProviderModels
        v-else-if="tab === 'models'"
        :provider="provider"
        :busy="busy"
        @save="save"
        @fetched="emit('reload')"
      />
      <ProviderPolicy v-else :provider="provider" :busy="busy" @save="save" />
    </div>
  </article>

  <Modal v-if="removing" :title="`删除「${provider.name}」`" @close="removing = false">
    <p>这会从本机引擎移除该供应商的接口、密钥与模型设置，删除后无法恢复。</p>
    <p v-if="usedBy.length" class="n-note caution">
      <span
        >{{ usedBy.map((a) => a.name).join('、') }} 正在使用它的模型，删除后会改用其他模型。</span
      >
    </p>
    <p v-if="inGroups.length" class="n-note caution">
      <span>{{ inGroups.length }} 个路由组包含它的模型，相应成员会失效。</span>
    </p>
    <EngineStatus :failure="failure" @dismiss="dismiss" />
    <div class="modal-actions">
      <button type="button" class="n-btn quiet" @click="removing = false">取消</button>
      <button type="button" class="n-btn caution" :disabled="!!busy" @click="remove">
        {{ busy === 'delete' ? '删除中…' : '确认删除' }}
      </button>
    </div>
  </Modal>
</template>

<style scoped>
.tests {
  margin: 0;
  padding: 0;
  border: 1px solid var(--hairline);
  background: var(--inset);
  list-style: none;
}
.tests li {
  display: grid;
  grid-template-columns: 90px minmax(0, 1fr) auto;
  gap: 12px;
  padding: 8px 12px;
  color: var(--positive);
  font-size: 12px;
  overflow-wrap: anywhere;
}
.tests li + li {
  border-top: 1px solid var(--hairline);
}
.tests li.bad {
  color: var(--negative);
}
</style>
