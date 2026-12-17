<script setup lang="ts">
import { computed, ref } from 'vue'
import { engine, messageOf } from '../../services/engine'
import type { EngineModel, EngineProvider } from '../../types/engine'
import type { ProviderChanges } from './draft'

const props = defineProps<{ provider: EngineProvider; busy: string }>()
const emit = defineEmits<{ save: [changes: ProviderChanges]; fetched: [] }>()

type Mode = 'list' | 'best' | 'picked' | 'none'
const modes: { id: Mode; name: string; help: string }[] = [
  { id: 'list', name: '跟随清单', help: '供应商列出什么就开放什么，清单过长时由引擎取推荐项。' },
  { id: 'best', name: '每系列最新', help: '每个模型系列只开放最新的一个，新版本上线后自动接替。' },
  { id: 'picked', name: '手选', help: '只开放勾选的模型。' },
  { id: 'none', name: '不开放', help: '保留密钥与余额查询，但不提供任何模型。' },
]
const savedMode = computed<Mode>(() =>
  props.provider.noModels
    ? 'none'
    : props.provider.chosen.length
      ? 'picked'
      : props.provider.bestInFamily
        ? 'best'
        : 'list',
)
const mode = ref<Mode>(savedMode.value)
const picked = ref(new Set(props.provider.chosen))
const unlisted = ref(props.provider.unlisted)
const typed = ref('')
const query = ref('')
const fetching = ref(false)
const said = ref('')
const problem = ref('')

const models = computed<EngineModel[]>(() => {
  const listed = props.provider.models ?? []
  const known = new Set(listed.map((model) => model.id))
  const extra = [...picked.value]
    .filter((id) => !known.has(id))
    .map((id) => ({ id, name: id, on: true, images: false }))
  const text = query.value.trim().toLowerCase()
  return [...listed, ...extra].filter(
    (model) => !text || `${model.id} ${model.name}`.toLowerCase().includes(text),
  )
})
const dirty = computed(
  () =>
    mode.value !== savedMode.value ||
    unlisted.value !== props.provider.unlisted ||
    (mode.value === 'picked' &&
      [...picked.value].sort().join('\n') !== [...props.provider.chosen].sort().join('\n')),
)
function serves(model: { id: string; on: boolean; best?: boolean }) {
  if (mode.value === 'none') return false
  if (mode.value === 'picked') return picked.value.has(model.id)
  return mode.value === 'best' ? !!model.best : model.on
}
function choose(next: Mode) {
  if (next === 'picked' && !picked.value.size)
    picked.value = new Set(models.value.filter(serves).map((model) => model.id))
  mode.value = next
}
function toggle(id: string) {
  const next = new Set(picked.value)
  if (!next.delete(id)) next.add(id)
  picked.value = next
}
function addTyped() {
  const ids = typed.value.split(/[\s,，]+/).filter(Boolean)
  if (!ids.length) return
  choose('picked')
  picked.value = new Set([...picked.value, ...ids])
  typed.value = ''
}
async function fetchList() {
  fetching.value = true
  said.value = ''
  problem.value = ''
  try {
    const reply = await engine.post<{ count: number; dropped?: string[] }>('provider/models', {
      id: props.provider.id,
    })
    said.value =
      `供应商清单共 ${reply.count} 个模型。` +
      (reply.dropped?.length ? `已下架并移出手选：${reply.dropped.join('、')}。` : '')
    emit('fetched')
  } catch (e) {
    problem.value = messageOf(e)
  } finally {
    fetching.value = false
  }
}
function submit() {
  problem.value = ''
  if (mode.value === 'picked' && !picked.value.size) {
    problem.value = '手选模式至少要勾选一个模型；不想提供模型请选「不开放」。'
    return
  }
  emit('save', {
    models: mode.value === 'picked' ? [...picked.value] : [],
    noModels: mode.value === 'none',
    bestInFamily: mode.value === 'best',
    unlisted: unlisted.value,
  })
}
</script>

<template>
  <section class="n-section">
    <div class="n-section-head">
      <h3>开放范围</h3>
      <div class="aside">
        <button type="button" class="n-btn small" :disabled="fetching || !!busy" @click="fetchList">
          {{ fetching ? '读取中…' : '更新模型清单' }}
        </button>
      </div>
    </div>
    <div class="n-seg modes" role="group" aria-label="模型开放范围">
      <button
        v-for="item in modes"
        :key="item.id"
        type="button"
        :aria-pressed="mode === item.id"
        @click="choose(item.id)"
      >
        {{ item.name }}
      </button>
    </div>
    <p class="n-help">{{ modes.find((item) => item.id === mode)!.help }}</p>
    <p v-if="provider.listError" class="n-note caution">
      <span>上次读取清单失败：{{ provider.listError }}</span>
    </p>
    <p v-if="problem" class="n-note negative" role="alert">
      <span>{{ problem }}</span>
    </p>
    <p v-else-if="said" class="n-note positive" role="status">
      <span>{{ said }}</span>
    </p>

    <template v-if="mode !== 'none'">
      <div class="filter">
        <input v-model="query" class="n-input" placeholder="筛选模型" aria-label="筛选模型" />
        <form @submit.prevent="addTyped">
          <input
            v-model="typed"
            class="n-input n-num"
            placeholder="清单里没有？直接填模型 ID"
            aria-label="手动添加模型 ID"
            spellcheck="false"
          />
          <button type="submit" class="n-btn" :disabled="!typed.trim()">加入手选</button>
        </form>
      </div>
      <div class="scroll">
        <table v-if="models.length" class="n-table">
          <thead>
            <tr>
              <th class="pick">开放</th>
              <th>模型</th>
              <th class="end">上下文</th>
              <th>能力</th>
              <th>所在路由组</th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="model in models" :key="model.id">
              <td class="pick">
                <input
                  type="checkbox"
                  :checked="serves(model)"
                  :disabled="mode !== 'picked'"
                  :aria-label="`开放 ${model.name}`"
                  @change="toggle(model.id)"
                />
              </td>
              <td>
                <span class="n-num">{{ model.id }}</span>
                <small v-if="model.name !== model.id">{{ model.name }}</small>
              </td>
              <td class="end n-num">
                {{ model.context ? `${Math.round(model.context / 1000)}K` : '未知' }}
              </td>
              <td>{{ model.images ? '文本、图像' : '文本' }}</td>
              <td class="n-num groups">{{ provider.groups?.[model.id]?.join(' ') || '—' }}</td>
            </tr>
          </tbody>
        </table>
        <p v-else class="n-empty">
          {{ query ? '没有匹配的模型。' : '清单为空，点「更新模型清单」从供应商读取。' }}
        </p>
      </div>
    </template>
    <label class="n-check"
      ><input v-model="unlisted" type="checkbox" /><span
        >不在 Agent 的模型列表里单独显示，只通过路由组或完整 ID 使用</span
      ></label
    >
    <div class="n-actions">
      <button type="button" class="n-btn light" :disabled="!dirty || !!busy" @click="submit">
        {{ busy === 'save' ? '保存中…' : '保存模型范围' }}
      </button>
    </div>
  </section>
</template>

<style scoped>
.modes {
  align-self: flex-start;
  max-width: 100%;
  overflow-x: auto;
}
.filter {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}
.filter > input {
  flex: 1 1 180px;
}
.filter form {
  display: flex;
  flex: 2 1 300px;
  gap: 8px;
}
.filter form input {
  flex: 1;
}
.scroll {
  max-height: 420px;
  overflow: auto;
  border: 1px solid var(--hairline);
}
.scroll thead th {
  position: sticky;
  top: 0;
  background: var(--surface);
}
.pick {
  width: 48px;
}
td small {
  display: block;
  color: var(--muted);
  font-size: 11px;
}
.night .groups {
  color: var(--muted);
  font-size: 11px;
  overflow-wrap: anywhere;
}
</style>
