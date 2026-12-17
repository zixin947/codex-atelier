<script setup lang="ts">
import { reactive, ref } from 'vue'
import { engine } from '../../services/engine'
import type { ProvidersState } from '../../types/engine'
import { useEngineAction } from '../../shared/engine/resource'
import EngineStatus from '../../shared/engine/EngineStatus.vue'
import { protocolNames } from './draft'

const emit = defineEmits<{ added: [state: ProvidersState, id?: string] }>()
const { busy, notice, failure, run, dismiss } = useEngineAction()

interface Detection {
  protocol: 'chat' | 'responses' | 'anthropic' | 'gemini'
  ok: boolean
  status?: number
  ms: number
  error?: string
  base: string
}
const form = reactive({ name: '', base: '', key: '', model: '' })
const found = ref<(Detection & { use: boolean })[]>([])

async function detect() {
  await run('detect', async () => {
    if (!/^https?:\/\//.test(form.base.trim())) throw new Error('接口地址需要以 http(s):// 开头。')
    const reply = await engine.post<{ results: Detection[] }>('provider/detect', {
      new: true,
      base: form.base.trim(),
      key: form.key.trim(),
      model: form.model.trim(),
    })
    found.value = reply.results.map((item) => ({ ...item, use: item.ok }))
    if (!found.value.some((item) => item.ok))
      throw new Error('这个地址没有识别到可用接口，请核对地址、密钥与测试模型。')
    return '已识别接口，确认勾选后接入。'
  })
}
async function submit() {
  await run('add', async () => {
    if (!form.name.trim()) throw new Error('先起一个显示名称。')
    const used = found.value.filter((item) => item.use)
    if (!used.length) throw new Error('至少勾选一个接口。')
    const before = await engine.get<ProvidersState>('providers')
    const had = new Set(before.providers.map((provider) => provider.id))
    const state = await engine.post<ProvidersState>('provider/save', {
      new: true,
      name: form.name.trim(),
      key: form.key.trim(),
      ...Object.fromEntries(used.map((item) => [item.protocol, item.base])),
    })
    emit('added', state, state.providers.find((provider) => !had.has(provider.id))?.id)
  })
}
</script>

<template>
  <form class="n-section" @submit.prevent="found.length ? submit() : detect()">
    <EngineStatus :notice="notice" :failure="failure" @dismiss="dismiss" />
    <div class="n-form-grid">
      <label class="n-form-field"
        ><span>显示名称</span><input v-model="form.name" class="n-input" maxlength="80"
      /></label>
      <label class="n-form-field"
        ><span>测试用模型（可选）</span
        ><input
          v-model="form.model"
          class="n-input n-num"
          placeholder="留空从清单里取一个"
          spellcheck="false"
      /></label>
      <label class="n-form-field wide"
        ><span>接口地址</span
        ><input
          v-model="form.base"
          class="n-input n-num"
          placeholder="https://api.example.com/v1"
          spellcheck="false"
          @input="found = []"
      /></label>
      <label class="n-form-field wide"
        ><span>API 密钥</span
        ><input
          v-model="form.key"
          class="n-input n-num"
          type="password"
          autocomplete="off"
          spellcheck="false"
      /></label>
    </div>
    <p class="n-help">识别时会向该地址发送几次最小请求，可能产生极少量用量；此时不保存任何内容。</p>
    <table v-if="found.length" class="n-table">
      <thead>
        <tr>
          <th>采用</th>
          <th>接口</th>
          <th>地址</th>
          <th class="end">结果</th>
        </tr>
      </thead>
      <tbody>
        <tr v-for="item in found" :key="item.protocol">
          <td>
            <input
              v-model="item.use"
              type="checkbox"
              :aria-label="`采用 ${protocolNames[item.protocol]} 接口`"
            />
          </td>
          <td>{{ protocolNames[item.protocol] }}</td>
          <td class="n-num address">{{ item.base }}</td>
          <td class="end" :class="item.ok ? 'good' : 'bad'">
            {{ item.ok ? `${item.ms} ms` : item.error || `HTTP ${item.status}` }}
          </td>
        </tr>
      </tbody>
    </table>
    <div class="n-actions">
      <button
        type="button"
        class="n-btn"
        :class="{ light: !found.length }"
        :disabled="!!busy || !form.base.trim()"
        @click="detect"
      >
        {{ busy === 'detect' ? '识别中…' : found.length ? '重新识别' : '识别接口' }}
      </button>
      <button v-if="found.length" type="submit" class="n-btn light" :disabled="!!busy">
        {{ busy === 'add' ? '接入中…' : '接入并读取模型' }}
      </button>
    </div>
  </form>
</template>

<style scoped>
.address {
  overflow-wrap: anywhere;
}
.good {
  color: var(--positive);
}
.bad {
  color: var(--negative);
}
</style>
