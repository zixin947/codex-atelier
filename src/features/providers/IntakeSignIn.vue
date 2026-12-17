<script setup lang="ts">
import { onUnmounted, ref } from 'vue'
import { engine, messageOf } from '../../services/engine'
import type { ProvidersState } from '../../types/engine'
import { useEngineAction } from '../../shared/engine/resource'
import EngineStatus from '../../shared/engine/EngineStatus.vue'
import Monogram from '../../shared/night/Monogram.vue'

const emit = defineEmits<{ added: [state: ProvidersState, id?: string] }>()
const { busy, notice, failure, run, dismiss } = useEngineAction()

interface SignIn {
  id: string
  agent: string
  url: string
  code?: string
  state: 'installing' | 'waiting' | 'done' | 'failed' | 'canceled'
  pasteCallback?: boolean
  pasteCode?: boolean
  user?: string
  error?: string
}
const services = [
  { agent: 'codex', name: 'ChatGPT', help: 'Plus、Pro、Business 订阅' },
  { agent: 'chatgpt-api', name: 'ChatGPT API', help: '用同一订阅走 OpenAI 官方接口' },
  {
    agent: 'claude',
    name: 'Claude',
    help: 'Pro、Max、Team 订阅',
    risk: 'Anthropic 可能限制在官方应用之外使用的 Claude 账号，登录前请自行评估。',
  },
  { agent: 'copilot', name: 'GitHub Copilot', help: '使用 GitHub 设备码登录' },
  { agent: 'grok', name: 'Grok', help: 'SuperGrok、X Premium+' },
]
const flow = ref<SignIn | null>(null)
const callback = ref('')
let timer = 0

async function begin(agent: string) {
  await run('begin', async () => {
    flow.value = await engine.post<SignIn>('signin', { agent })
    follow()
  })
}
function follow() {
  clearTimeout(timer)
  timer = window.setTimeout(async () => {
    const current = flow.value
    if (!current) return
    try {
      const next = await engine.get<SignIn>(`signin/${current.id}`)
      if (flow.value?.id !== next.id) return
      flow.value = next
      if (next.state === 'done') {
        emit('added', await engine.get<ProvidersState>('providers'), next.agent)
        return
      }
      if (next.state === 'failed' || next.state === 'canceled') return
      follow()
    } catch (e) {
      failure.value = messageOf(e)
    }
  }, 1500)
}
async function copy() {
  await navigator.clipboard.writeText(flow.value!.url)
  notice.value = '已复制登录地址，请在浏览器里打开。'
}
async function cancel() {
  const id = flow.value!.id
  clearTimeout(timer)
  flow.value = null
  await run('cancel', async () => {
    await engine.post(`signin/${id}/cancel`)
  })
}
async function submitCallback() {
  await run('callback', async () => {
    await engine.post(`signin/${flow.value!.id}/callback`, { url: callback.value.trim() })
    callback.value = ''
    return '已提交，正在等待引擎确认登录。'
  })
}
onUnmounted(() => {
  clearTimeout(timer)
  /* 离开页面时不留下等待中的登录流程。 */
  if (flow.value && (flow.value.state === 'waiting' || flow.value.state === 'installing'))
    void engine.post(`signin/${flow.value.id}/cancel`).catch(() => undefined)
})
</script>

<template>
  <section class="n-section">
    <EngineStatus :notice="notice" :failure="failure" @dismiss="dismiss" />
    <div v-if="flow" class="flow">
      <p v-if="flow.state === 'failed'" class="n-note negative" role="alert">
        <span>登录失败：{{ flow.error || '引擎没有给出原因。' }}</span>
      </p>
      <p v-else-if="flow.state === 'canceled'" class="n-note">
        <span>登录已取消。</span>
      </p>
      <template v-else>
        <p class="n-help" role="status">
          {{
            flow.state === 'installing'
              ? '引擎正在准备登录所需的命令行工具…'
              : '在浏览器里打开下面的地址完成登录，本页会自动继续。'
          }}
        </p>
        <dl v-if="flow.url" class="n-facts">
          <dt>登录地址</dt>
          <dd class="n-num">{{ flow.url }}</dd>
          <template v-if="flow.code">
            <dt>验证码</dt>
            <dd class="n-num code">{{ flow.code }}</dd>
          </template>
        </dl>
        <form
          v-if="flow.pasteCallback || flow.pasteCode"
          class="callback"
          @submit.prevent="submitCallback"
        >
          <input
            v-model="callback"
            class="n-input n-num"
            :placeholder="flow.pasteCode ? '粘贴页面给出的代码' : '浏览器没有跳回？粘贴最后的地址'"
            aria-label="登录回调"
            autocomplete="off"
          />
          <button type="submit" class="n-btn" :disabled="!callback.trim() || !!busy">提交</button>
        </form>
      </template>
      <div class="n-actions">
        <button
          v-if="flow.state === 'waiting' && flow.url"
          type="button"
          class="n-btn light"
          @click="copy"
        >
          复制登录地址
        </button>
        <button
          type="button"
          class="n-btn quiet"
          @click="
            flow.state === 'waiting' || flow.state === 'installing' ? cancel() : (flow = null)
          "
        >
          {{ flow.state === 'waiting' || flow.state === 'installing' ? '取消登录' : '返回' }}
        </button>
      </div>
    </div>
    <ul v-else class="services">
      <li v-for="item in services" :key="item.agent">
        <Monogram :name="item.name" />
        <div>
          <b>{{ item.name }}</b>
          <p class="n-help">{{ item.help }}</p>
          <p v-if="item.risk" class="n-help risk">{{ item.risk }}</p>
        </div>
        <button type="button" class="n-btn small" :disabled="!!busy" @click="begin(item.agent)">
          登录
        </button>
      </li>
    </ul>
    <p class="n-help">
      Cursor、Qoder、ZCode 等其他订阅在<RouterLink
        class="n-link"
        to="/gateway/console?view=providers"
        >引擎控制台</RouterLink
      >登录。
    </p>
  </section>
</template>

<style scoped>
.flow {
  display: flex;
  flex-direction: column;
  gap: 12px;
}
.code {
  font-size: 18px;
  letter-spacing: 0.12em;
}
.callback {
  display: flex;
  gap: 8px;
}
.callback input {
  flex: 1;
}
.services {
  margin: 0;
  padding: 0;
  border: 1px solid var(--hairline);
  list-style: none;
}
.services li {
  display: grid;
  grid-template-columns: auto minmax(0, 1fr) auto;
  align-items: center;
  gap: 12px;
  padding: 12px 14px;
}
.services li + li {
  border-top: 1px solid var(--hairline);
}
.services b {
  font-size: 13px;
}
.risk {
  color: var(--caution);
}
</style>
