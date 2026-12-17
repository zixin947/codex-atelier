<script setup lang="ts">
import { computed, ref } from 'vue'
import { engine, messageOf } from '../../services/engine'
import type { EngineGateway, EngineProvider } from '../../types/engine'
import Icon from '../../shared/components/Icon.vue'
import Modal from '../../shared/components/Modal.vue'

const props = defineProps<{ gateway: EngineGateway; providers: EngineProvider[] }>()
const emit = defineEmits<{ changed: [] }>()

const endpoints = computed(() => [
  { name: 'Responses', path: '/v1/responses', clients: 'Codex、OpenAI SDK' },
  { name: 'Chat Completions', path: '/v1/chat/completions', clients: '多数兼容客户端' },
  { name: 'Messages', path: '/v1/messages', clients: 'Claude Code、Anthropic SDK' },
  { name: 'Gemini', path: '/v1beta/models', clients: 'Gemini CLI、Google SDK' },
  { name: '模型清单', path: '/v1/models', clients: '列出下方全部可用模型' },
])
const models = computed(() => [
  ...(props.gateway.groups ?? []).map((group) => ({
    id: group.id,
    name: group.name,
    from: group.providers.join(' → '),
  })),
  ...props.providers
    .filter((provider) => !provider.off && !provider.unlisted)
    .flatMap((provider) =>
      (provider.models ?? [])
        .filter((model) => (provider.chosen.length ? provider.chosen.includes(model.id) : model.on))
        .map((model) => ({
          id: `${provider.id}/${model.id}`,
          name: model.name,
          from: provider.name,
        })),
    ),
])
const sample = computed(
  () =>
    `curl ${props.gateway.url}/v1/chat/completions \\\n  -H "Authorization: Bearer <调用密钥>" \\\n  -H "Content-Type: application/json" \\\n  -d '{"model":"${models.value[0]?.id ?? 'provider/model'}","messages":[{"role":"user","content":"ping"}]}'`,
)
const copied = ref('')
const lanAsk = ref(false)
const lanError = ref('')
const lanBusy = ref(false)

async function copy(text: string) {
  await navigator.clipboard.writeText(text)
  copied.value = text
  window.setTimeout(() => {
    if (copied.value === text) copied.value = ''
  }, 1600)
}
async function setLan(on: boolean) {
  lanBusy.value = true
  lanError.value = ''
  try {
    await engine.post('settings/lan', { on })
    lanAsk.value = false
    emit('changed')
  } catch (e) {
    lanError.value = messageOf(e)
  } finally {
    lanBusy.value = false
  }
}
</script>

<template>
  <section class="n-panel endpoint" data-corner="tl">
    <header class="head">
      <div>
        <p class="n-label">ENDPOINT · 接入地址</p>
        <p class="url n-num">{{ gateway.url }}</p>
      </div>
      <button type="button" class="n-btn small" @click="copy(gateway.url)">
        <Icon :name="copied === gateway.url ? 'check' : 'copy'" :size="14" />复制
      </button>
    </header>
    <table class="n-table">
      <thead>
        <tr>
          <th>协议</th>
          <th>路径</th>
          <th>常见客户端</th>
          <th class="end"><span class="sr-only">复制</span></th>
        </tr>
      </thead>
      <tbody>
        <tr v-for="item in endpoints" :key="item.path">
          <td>{{ item.name }}</td>
          <td class="n-num">{{ item.path }}</td>
          <td class="muted">{{ item.clients }}</td>
          <td class="end">
            <button
              type="button"
              class="n-btn small icon quiet"
              :aria-label="`复制 ${item.name} 地址`"
              @click="copy(gateway.url + item.path)"
            >
              <Icon :name="copied === gateway.url + item.path ? 'check' : 'copy'" :size="14" />
            </button>
          </td>
        </tr>
      </tbody>
    </table>
    <div class="block">
      <div class="n-section-head">
        <h3>调用示例</h3>
        <button type="button" class="n-link" @click="copy(sample)">
          {{ copied === sample ? '已复制' : '复制' }}
        </button>
      </div>
      <pre class="sample n-num">{{ sample }}</pre>
    </div>
    <div class="block lan">
      <div>
        <b>局域网访问</b>
        <p class="n-help">
          {{
            gateway.lan
              ? `同一网络的设备可以通过 ${(gateway.lanURLs ?? []).join('、') || '本机局域网地址'} 访问，需要调用密钥。`
              : '关闭时只有本机程序能连接网关。Atelier 每次启动引擎都会重新关闭它。'
          }}
        </p>
      </div>
      <button
        type="button"
        role="switch"
        class="n-switch"
        :aria-checked="gateway.lan"
        :disabled="lanBusy"
        @click="gateway.lan ? setLan(false) : (lanAsk = true)"
      >
        <span class="n-switch-track"><i /></span>
      </button>
    </div>
    <p v-if="lanError && !lanAsk" class="n-note negative block-note" role="alert">
      <span>{{ lanError }}</span>
    </p>
    <div class="block">
      <div class="n-section-head">
        <h3>可用模型</h3>
        <span class="n-num muted">{{ models.length }}</span>
      </div>
      <ul class="models">
        <li v-for="model in models" :key="model.id">
          <button type="button" class="n-num" :title="`复制 ${model.id}`" @click="copy(model.id)">
            {{ model.id }}
          </button>
          <span class="muted">{{ model.from }}</span>
        </li>
      </ul>
    </div>
  </section>

  <Modal v-if="lanAsk" title="开放局域网访问" @close="lanAsk = false">
    <p>
      开启后，同一网络里的其他设备可以连接这台电脑上的网关，并使用你的供应商额度。每个请求都必须携带调用密钥。
    </p>
    <p class="muted">Atelier 下次启动引擎时会重新关闭局域网访问。</p>
    <p v-if="lanError" class="n-note negative" role="alert">
      <span>{{ lanError }}</span>
    </p>
    <div class="modal-actions">
      <button type="button" class="n-btn quiet" @click="lanAsk = false">取消</button>
      <button type="button" class="n-btn caution" :disabled="lanBusy" @click="setLan(true)">
        开放
      </button>
    </div>
  </Modal>
</template>

<style scoped>
.head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 16px 18px;
  border-bottom: 1px solid var(--hairline);
}
.url {
  margin: 4px 0 0;
  color: var(--signal);
  font-size: 20px;
  overflow-wrap: anywhere;
}
.muted {
  color: var(--muted);
  font-size: 12px;
}
.block {
  display: flex;
  flex-direction: column;
  gap: 10px;
  padding: 14px 18px;
  border-top: 1px solid var(--hairline);
}
.block-note {
  margin: 0 18px 14px;
}
.sample {
  margin: 0;
  padding: 12px 14px;
  overflow-x: auto;
  border: 1px solid var(--hairline);
  background: var(--screen);
  color: var(--on-screen);
  font-size: 11px;
  line-height: 1.7;
  white-space: pre;
}
.lan {
  flex-direction: row;
  align-items: center;
  justify-content: space-between;
}
.lan b {
  font-size: 13px;
}
.models {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(240px, 1fr));
  gap: 4px 16px;
  max-height: 220px;
  margin: 0;
  padding: 0;
  overflow-y: auto;
  list-style: none;
}
.models li {
  display: flex;
  align-items: baseline;
  gap: 8px;
  min-width: 0;
}
.models button {
  overflow: hidden;
  padding: 2px 0;
  border: 0;
  background: none;
  color: var(--ink);
  font-size: 12px;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.models button:hover {
  color: var(--signal);
}
.models .muted {
  overflow: hidden;
  font-size: 11px;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.sr-only {
  position: absolute;
  width: 1px;
  height: 1px;
  overflow: hidden;
  clip-path: inset(50%);
}
</style>
