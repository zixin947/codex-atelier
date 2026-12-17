<script setup lang="ts">
import { computed, reactive } from 'vue'
import { engine } from '../../services/engine'
import type { GroupsState } from '../../types/engine'
import { useEngineAction } from '../../shared/engine/resource'
import EngineStatus from '../../shared/engine/EngineStatus.vue'
import { firstTokenChoices, patienceChoices } from './strategies'

const props = defineProps<{ state: GroupsState }>()
const emit = defineEmits<{ changed: [state: GroupsState] }>()
const { busy, failure, run, dismiss } = useEngineAction()

const initial = () => ({ ...props.state.defaults })
const form = reactive(initial())
const dirty = computed(() => JSON.stringify(form) !== JSON.stringify(initial()))
/* 全局默认里「跟随默认」没有意义，去掉 0 这一项。 */
const firstTokens = firstTokenChoices.filter((item) => item.value !== 0)
const patiences = patienceChoices.filter((item) => item.value !== 0)

const post = (name: string, path: string, body: object) =>
  run(name, async () => emit('changed', await engine.post<GroupsState>(path, body)))
function skip(id: string, on: boolean) {
  const now = props.state.skip ?? []
  void post('skip', 'groups/skip', { skip: on ? [...now, id] : now.filter((item) => item !== id) })
}
</script>

<template>
  <section class="n-panel defaults">
    <div class="n-rack-head"><p class="n-label">DEFAULTS · 全局默认</p></div>
    <div class="body">
      <EngineStatus :failure="failure" @dismiss="dismiss" />
      <label class="n-form-field"
        ><span>迟迟不出字</span
        ><select v-model.number="form.firstToken" class="n-select">
          <option v-if="form.firstToken === 0" :value="0">引擎默认</option>
          <option v-for="item in firstTokens" :key="item.value" :value="item.value">
            {{ item.name }}
          </option>
        </select></label
      >
      <label class="n-form-field"
        ><span>成员全都忙</span
        ><select v-model.number="form.patience" class="n-select">
          <option v-if="form.patience === 0" :value="0">引擎默认（最多再等 60 秒）</option>
          <option v-for="item in patiences" :key="item.value" :value="item.value">
            {{ item.name }}
          </option>
        </select></label
      >
      <label class="n-check"
        ><input v-model="form.sink" type="checkbox" /><span>被限流的成员排到最后</span></label
      >
      <button
        type="button"
        class="n-btn small light"
        :disabled="!dirty || !!busy"
        @click="post('defaults', 'groups/defaults', form)"
      >
        保存默认值
      </button>
      <hr />
      <button
        type="button"
        role="switch"
        class="n-switch"
        :aria-checked="state.found"
        :disabled="!!busy"
        @click="post('found', 'groups/found', { on: !state.found })"
      >
        <span class="n-switch-track"><i /></span>同名模型自动成组
      </button>
      <template v-if="state.found && state.skippable?.length">
        <p class="n-help">不参与自动成组的供应商：</p>
        <label v-for="item in state.skippable" :key="item.id" class="n-check">
          <input
            type="checkbox"
            :checked="state.skip?.includes(item.id)"
            :disabled="!!busy"
            @change="skip(item.id, ($event.target as HTMLInputElement).checked)"
          />
          <span>{{ item.name }}</span>
        </label>
      </template>
    </div>
  </section>
</template>

<style scoped>
.body {
  display: flex;
  flex-direction: column;
  gap: 12px;
  padding: 14px 12px;
}
.body > button.n-btn {
  align-self: flex-end;
}
hr {
  width: 100%;
  margin: 2px 0;
  border: 0;
  border-top: 1px solid var(--hairline);
}
</style>
