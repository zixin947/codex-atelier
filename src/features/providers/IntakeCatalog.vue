<script setup lang="ts">
import { computed, reactive, ref } from 'vue'
import { engine } from '../../services/engine'
import type { ProviderPreset, ProvidersState } from '../../types/engine'
import { useEngineAction } from '../../shared/engine/resource'
import EngineStatus from '../../shared/engine/EngineStatus.vue'
import Monogram from '../../shared/night/Monogram.vue'
import { protocolNames } from './draft'

const props = defineProps<{ presets: ProviderPreset[] }>()
const emit = defineEmits<{ added: [state: ProvidersState, id?: string] }>()
const { busy, failure, run, dismiss } = useEngineAction()

const kinds = [
  { id: 'vendor', name: '模型厂商' },
  { id: 'relay', name: '聚合与中转' },
  { id: 'local', name: '本机运行' },
] as const
/* 需要云项目、访问密钥对等额外材料的预设，接入表单仍在引擎控制台。 */
const special = (preset: ProviderPreset) =>
  !!preset.vertex || preset.kind === 'remote' || (!!preset.decide && !preset.chat)
const kind = ref<(typeof kinds)[number]['id']>('vendor')
const query = ref('')
const picked = ref<ProviderPreset | null>(null)
const form = reactive({ name: '', key: '', region: '', endpoint: '' })

const shown = computed(() => {
  const text = query.value.trim().toLowerCase()
  return props.presets.filter(
    (preset) =>
      !special(preset) &&
      (text
        ? `${preset.id} ${preset.name}`.toLowerCase().includes(text)
        : preset.kind === kind.value),
  )
})
function speaks(preset: ProviderPreset) {
  return (['responses', 'chat', 'anthropic'] as const)
    .filter((key) => preset[key])
    .map((key) => protocolNames[key])
    .join(' · ')
}
function pick(preset: ProviderPreset) {
  dismiss()
  picked.value = preset
  Object.assign(form, {
    name: preset.name,
    key: '',
    region: preset.regions?.[0]?.id ?? '',
    endpoint: '',
  })
}
async function submit() {
  const preset = picked.value!
  await run('add', async () => {
    if (!form.key.trim() && !preset.noKey) throw new Error('需要填写 API 密钥。')
    if (preset.endpoint && !form.endpoint.trim()) throw new Error('需要填写你的资源地址。')
    const region = preset.regions?.find((item) => item.id === form.region)
    const known = new Set(props.presets.filter((item) => item.added).map((item) => item.id))
    const state = await engine.post<ProvidersState>('provider/save', {
      new: true,
      id: preset.id,
      preset: preset.id,
      name: form.name.trim() || preset.name,
      key: form.key.trim(),
      chat: preset.endpoint ? form.endpoint.trim() : (region?.chat ?? preset.chat ?? ''),
      responses: region ? (region.responses ?? '') : (preset.responses ?? ''),
      anthropic: region ? (region.anthropic ?? '') : (preset.anthropic ?? ''),
      decide: region?.decide ?? preset.decide ?? '',
      catalog: (preset as { catalog?: string }).catalog ?? '',
    })
    const ids = state.providers.map((provider) => provider.id)
    const mine = known.has(preset.id)
      ? ids.filter((id) => id.startsWith(`${preset.id}-`)).at(-1)
      : preset.id
    emit('added', state, mine ?? ids.at(-1))
  })
}
</script>

<template>
  <EngineStatus :failure="failure" @dismiss="dismiss" />
  <form v-if="picked" class="n-section" @submit.prevent="submit">
    <div class="n-section-head">
      <h3>{{ picked.name }}</h3>
      <div class="aside">
        <button type="button" class="n-link" @click="picked = null">返回目录</button>
      </div>
    </div>
    <div class="n-form-grid">
      <label class="n-form-field"
        ><span>显示名称</span><input v-model="form.name" class="n-input" maxlength="80"
      /></label>
      <label v-if="picked.regions?.length" class="n-form-field"
        ><span>{{ picked.regionLabel ? '套餐' : '区域或套餐' }}</span
        ><select v-model="form.region" class="n-select">
          <option v-for="region in picked.regions" :key="region.id" :value="region.id">
            {{ region.name }}
          </option>
        </select></label
      >
      <label v-if="picked.endpoint" class="n-form-field wide"
        ><span>资源地址</span
        ><input
          v-model="form.endpoint"
          class="n-input n-num"
          :placeholder="picked.endpointHint || 'https://…'"
          spellcheck="false"
      /></label>
      <label class="n-form-field wide"
        ><span>API 密钥{{ picked.noKey ? '（可以不填）' : '' }}</span
        ><input
          v-model="form.key"
          class="n-input n-num"
          type="password"
          autocomplete="off"
          spellcheck="false"
      /></label>
    </div>
    <p v-if="picked.keysUrl" class="n-help">
      密钥在供应商控制台创建：<span class="n-num">{{ picked.keysUrl }}</span>
    </p>
    <div class="n-actions">
      <button type="submit" class="n-btn light" :disabled="!!busy">
        {{ busy ? '接入中…' : '接入并读取模型' }}
      </button>
    </div>
  </form>

  <template v-else>
    <div class="tools">
      <div class="n-seg" role="group" aria-label="供应商类型">
        <button
          v-for="item in kinds"
          :key="item.id"
          type="button"
          :aria-pressed="!query.trim() && kind === item.id"
          @click="((kind = item.id), (query = ''))"
        >
          {{ item.name }}
        </button>
      </div>
      <input v-model="query" class="n-input" placeholder="搜索名称" aria-label="搜索供应商" />
    </div>
    <ul class="catalog">
      <li v-for="preset in shown" :key="preset.id">
        <button type="button" @click="pick(preset)">
          <Monogram :name="preset.name" />
          <span class="text">
            <b>{{ preset.name }}</b>
            <small>{{ speaks(preset) || '兼容接口' }}</small>
          </span>
          <span v-if="preset.added" class="n-tag positive">已接入</span>
        </button>
      </li>
    </ul>
    <p v-if="!shown.length" class="n-empty">
      目录里没有匹配项。可以改用「自定义接口」填写地址接入。
    </p>
    <p class="n-help">
      Google Vertex AI、远程引擎与决策类接口需要额外材料，请在<RouterLink
        class="n-link"
        to="/gateway/console?view=providers"
        >引擎控制台</RouterLink
      >接入。
    </p>
  </template>
</template>

<style scoped>
.tools {
  display: flex;
  flex-wrap: wrap;
  gap: 10px;
}
.tools input {
  flex: 1 1 180px;
}
.catalog {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(220px, 1fr));
  gap: 8px;
  margin: 0;
  padding: 0;
  list-style: none;
}
.catalog button {
  display: flex;
  align-items: center;
  gap: 10px;
  width: 100%;
  min-height: 54px;
  padding: 8px 10px;
  border: 1px solid var(--hairline);
  background: var(--inset);
  color: var(--ink);
  text-align: left;
}
.catalog button:hover {
  border-color: var(--muted);
}
.catalog button:focus-visible {
  outline: 2px solid var(--focus);
  outline-offset: 2px;
}
.catalog .text {
  flex: 1;
  min-width: 0;
}
.catalog b,
.catalog small {
  display: block;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.catalog b {
  font-size: 13px;
}
.catalog small {
  color: var(--muted);
  font-size: 11px;
}
</style>
