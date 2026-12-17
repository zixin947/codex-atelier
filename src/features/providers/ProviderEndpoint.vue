<script setup lang="ts">
import { computed, reactive, ref } from 'vue'
import type { EngineProvider } from '../../types/engine'
import { formatHeaders, parseHeaders, type ProviderChanges } from './draft'

const props = defineProps<{ provider: EngineProvider; busy: string }>()
const emit = defineEmits<{ save: [changes: ProviderChanges] }>()

const initial = () => ({
  id: props.provider.id,
  name: props.provider.name,
  responses: props.provider.responses,
  chat: props.provider.chat,
  anthropic: props.provider.anthropic,
  gemini: props.provider.gemini ?? '',
  headers: formatHeaders(props.provider.headers),
  proxyMode: !props.provider.proxy
    ? 'global'
    : props.provider.proxy === 'direct'
      ? 'direct'
      : 'custom',
  proxy: props.provider.proxy === 'direct' ? '' : props.provider.proxy,
})
const form = reactive(initial())
const problem = ref('')
const dirty = computed(() => JSON.stringify(form) !== JSON.stringify(initial()))
/* 登录型订阅没有可改的接口地址。 */
const addressed = computed(() => !props.provider.account)
const urls = [
  { key: 'responses', label: 'Responses 接口', hint: 'https://…/v1' },
  { key: 'chat', label: 'Chat Completions 接口', hint: 'https://…/v1' },
  { key: 'anthropic', label: 'Messages 接口', hint: 'https://…' },
  { key: 'gemini', label: 'Gemini 接口', hint: 'https://…/v1beta' },
] as const

function submit() {
  problem.value = ''
  const id = form.id.trim()
  if (!/^[a-z0-9][a-z0-9-]*$/.test(id)) {
    problem.value = '标识只能用小写字母、数字和连字符。'
    return
  }
  if (addressed.value && !urls.some(({ key }) => form[key].trim()) && !props.provider.decide) {
    problem.value = '至少保留一个接口地址。'
    return
  }
  const { headers, bad } = parseHeaders(form.headers)
  if (bad) {
    problem.value = `请求头这一行缺少名称或值：${bad}`
    return
  }
  if (form.proxyMode === 'custom' && !form.proxy.trim()) {
    problem.value = '选择自定义代理后需要填写代理地址。'
    return
  }
  emit('save', {
    id,
    name: form.name.trim() || props.provider.name,
    responses: form.responses.trim(),
    chat: form.chat.trim(),
    anthropic: form.anthropic.trim(),
    gemini: form.gemini.trim(),
    headers,
    proxy:
      form.proxyMode === 'global' ? '' : form.proxyMode === 'direct' ? 'direct' : form.proxy.trim(),
  })
}
</script>

<template>
  <form class="n-section" @submit.prevent="submit">
    <div class="n-form-grid">
      <label class="n-form-field"
        ><span>显示名称</span><input v-model="form.name" class="n-input" maxlength="80"
      /></label>
      <label class="n-form-field"
        ><span>标识（模型引用前缀）</span
        ><input v-model="form.id" class="n-input n-num" spellcheck="false"
      /></label>
    </div>
    <div v-if="addressed" class="n-form-grid">
      <label v-for="url in urls" :key="url.key" class="n-form-field"
        ><span>{{ url.label }}</span
        ><input
          v-model="form[url.key]"
          class="n-input n-num"
          :placeholder="url.hint"
          spellcheck="false"
      /></label>
    </div>
    <p v-else class="n-help">
      这是 {{ provider.account?.agentName }} 的登录账号，接口地址由引擎按官方登录态确定。
    </p>
    <div class="n-form-grid">
      <label class="n-form-field wide"
        ><span>附加请求头（每行一个，格式为 名称: 值）</span
        ><textarea v-model="form.headers" class="n-input headers" rows="3" spellcheck="false" />
      </label>
      <label class="n-form-field"
        ><span>代理</span
        ><select v-model="form.proxyMode" class="n-select">
          <option value="global">跟随引擎全局设置</option>
          <option value="direct">直连</option>
          <option value="custom">自定义</option>
        </select></label
      >
      <label v-if="form.proxyMode === 'custom'" class="n-form-field"
        ><span>代理地址</span
        ><input
          v-model="form.proxy"
          class="n-input n-num"
          placeholder="http://127.0.0.1:7890"
          spellcheck="false"
      /></label>
    </div>
    <p v-if="problem" class="n-note negative" role="alert">
      <span>{{ problem }}</span>
    </p>
    <div class="n-actions">
      <RouterLink class="n-btn quiet" :to="`/gateway/console?view=providers&edit=${provider.id}`"
        >证书、响应头等高级项</RouterLink
      >
      <button type="submit" class="n-btn light" :disabled="!dirty || !!busy">
        {{ busy === 'save' ? '保存中…' : '保存接口' }}
      </button>
    </div>
  </form>
</template>

<style scoped>
.night textarea.headers {
  min-height: 72px;
}
</style>
