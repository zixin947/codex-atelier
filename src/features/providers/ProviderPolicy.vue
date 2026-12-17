<script setup lang="ts">
import { computed, reactive, ref } from 'vue'
import type { EngineProvider } from '../../types/engine'
import { affinities, routings, type ProviderChanges } from './draft'

const props = defineProps<{ provider: EngineProvider; busy: string }>()
const emit = defineEmits<{ save: [changes: ProviderChanges] }>()

const initial = () => ({
  routing: props.provider.routing,
  affinity: props.provider.affinity,
  sink: !!props.provider.sink,
  maxConcurrency: props.provider.maxConcurrency ?? ('' as number | ''),
  maxRPM: props.provider.maxRPM || ('' as number | ''),
  priceRate: props.provider.priceRate || ('' as number | ''),
})
const form = reactive(initial())
const problem = ref('')
const dirty = computed(() => JSON.stringify(form) !== JSON.stringify(initial()))

function whole(value: number | '', name: string, max: number): number | null {
  if (value === '') return null
  if (!Number.isInteger(value) || value < 0 || value > max)
    throw new Error(`${name}需要 0–${max} 的整数，留空表示不限。`)
  return value
}
function submit() {
  problem.value = ''
  try {
    if (form.priceRate !== '' && !(form.priceRate > 0)) throw new Error('价格倍率需要大于 0。')
    emit('save', {
      routing: form.routing,
      affinity: form.affinity,
      sink: form.sink,
      maxConcurrency: whole(form.maxConcurrency, '并发上限', 1000),
      maxRPM: whole(form.maxRPM, '每分钟请求数', 100000),
      priceRate: form.priceRate === '' ? null : form.priceRate,
    })
  } catch (e) {
    problem.value = (e as Error).message
  }
}
</script>

<template>
  <form class="n-section" @submit.prevent="submit">
    <div class="n-section-head"><h3>多把密钥怎么轮用</h3></div>
    <div class="options" role="radiogroup" aria-label="调度策略">
      <label v-for="item in routings" :key="item.id" :class="{ on: form.routing === item.id }">
        <input v-model="form.routing" type="radio" name="routing" :value="item.id" />
        <span
          ><b>{{ item.name }}</b
          ><small>{{ item.help }}</small></span
        >
      </label>
    </div>
    <div class="n-form-grid">
      <label class="n-form-field"
        ><span>会话保持</span
        ><select v-model="form.affinity" class="n-select">
          <option v-for="item in affinities" :key="item.id" :value="item.id">
            {{ item.name }} — {{ item.help }}
          </option>
        </select></label
      >
      <label class="n-form-field"
        ><span>并发上限（留空不限）</span
        ><input
          v-model.number="form.maxConcurrency"
          class="n-input n-num"
          type="number"
          min="0"
          max="1000"
      /></label>
      <label class="n-form-field"
        ><span>每分钟请求数（留空不限）</span
        ><input v-model.number="form.maxRPM" class="n-input n-num" type="number" min="0"
      /></label>
      <label class="n-form-field"
        ><span>价格倍率（留空按原价）</span
        ><input
          v-model.number="form.priceRate"
          class="n-input n-num"
          type="number"
          min="0"
          step="0.01"
      /></label>
    </div>
    <label class="n-check"
      ><input v-model="form.sink" type="checkbox" :disabled="form.routing === 'rotate'" /><span
        >被限流的密钥排到最后，等其他密钥都试过再用</span
      ></label
    >
    <p v-if="problem" class="n-note negative" role="alert">
      <span>{{ problem }}</span>
    </p>
    <div class="n-actions">
      <RouterLink class="n-btn quiet" :to="`/gateway/console?view=providers&edit=${provider.id}`"
        >分时倍率、排队等高级项</RouterLink
      >
      <button type="submit" class="n-btn light" :disabled="!dirty || !!busy">
        {{ busy === 'save' ? '保存中…' : '保存调度' }}
      </button>
    </div>
  </form>
</template>

<style scoped>
.options {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(230px, 1fr));
  gap: 8px;
}
.options label {
  display: flex;
  gap: 10px;
  padding: 10px 12px;
  border: 1px solid var(--hairline);
  background: var(--inset);
  cursor: pointer;
}
.options label:hover {
  border-color: var(--muted);
}
.options label.on {
  border-color: var(--signal);
  background: var(--signal-wash);
}
.options label:has(input:focus-visible) {
  outline: 2px solid var(--focus);
  outline-offset: 2px;
}
.options input {
  margin: 3px 0 0;
  accent-color: var(--signal);
}
.options b {
  display: block;
  font-size: 13px;
}
.options small {
  color: var(--muted);
  font-size: 11px;
  line-height: 1.5;
}
</style>
