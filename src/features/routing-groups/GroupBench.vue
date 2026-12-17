<script setup lang="ts">
import { computed, reactive, ref } from 'vue'
import { engine } from '../../services/engine'
import type { EngineGroup, GroupsState } from '../../types/engine'
import { useEngineAction } from '../../shared/engine/resource'
import EngineStatus from '../../shared/engine/EngineStatus.vue'
import Modal from '../../shared/components/Modal.vue'
import GroupMembers from './GroupMembers.vue'
import { affinities } from '../providers/draft'
import {
  firstTokenChoices,
  groupRoutings,
  groupSaveBody,
  patienceChoices,
  type GroupChanges,
} from './strategies'

const props = defineProps<{ group: EngineGroup; state: GroupsState }>()
const emit = defineEmits<{ changed: [state: GroupsState, id?: string] }>()
const { busy, notice, failure, run, dismiss } = useEngineAction()

const sinkOf = (group: EngineGroup) => (group.sink ? 'sink' : group.noSink ? 'keep' : '')
const initial = () => ({
  id: props.group.id,
  name: props.group.name,
  members: [...props.group.members],
  off: [...(props.group.off ?? [])],
  routing: props.group.routing ?? '',
  pick: (props.group.pick as string | undefined) ?? '',
  affinity: props.group.affinity ?? '',
  sink: sinkOf(props.group),
  firstToken: props.group.firstToken ?? 0,
  patience: props.group.patience ?? 0,
})
const form = reactive(initial())
const removing = ref(false)
const problem = ref('')
const dirty = computed(() => JSON.stringify(form) !== JSON.stringify(initial()))
const advanced = computed(() => {
  const parts = []
  if (props.group.rules?.length) parts.push(`${props.group.rules.length} 条分流规则`)
  if (props.group.match?.length) parts.push(`${props.group.match.length} 条匹配模式`)
  if (props.group.classifier) parts.push('任务分类模型')
  return parts
})
const withValue = <T extends { value: number }>(list: T[], value: number) =>
  list.some((item) => item.value === value)
    ? list
    : [...list, { value, name: `${value} 秒` } as unknown as T]

async function save() {
  problem.value = ''
  if (!/^[a-z0-9][a-z0-9.-]*$/.test(form.id.trim())) {
    problem.value = '标识只能用小写字母、数字、点和连字符。'
    return
  }
  if (!form.members.length && !props.group.match?.length) {
    problem.value = '路由组至少要有一个成员。'
    return
  }
  const changes: GroupChanges = {
    id: form.id.trim(),
    name: form.name.trim() || form.id.trim(),
    members: form.members,
    off: form.off,
    routing: form.routing,
    pick: form.pick,
    affinity: form.affinity,
    sink: form.sink === 'sink',
    noSink: form.sink === 'keep',
    firstToken: form.firstToken,
    patience: form.patience,
  }
  await run('save', async () => {
    const state = await engine.post<GroupsState>('groups/save', groupSaveBody(props.group, changes))
    emit('changed', state, changes.id)
    return '已保存。'
  })
}
async function copy() {
  await run('copy', async () => {
    const before = new Set(props.state.groups.map((group) => group.id))
    const state = await engine.post<GroupsState>('groups/copy', {
      id: props.group.id,
      name: `${props.group.name} 副本`,
    })
    emit('changed', state, state.groups.find((group) => !before.has(group.id))?.id)
  })
}
async function remove() {
  const done = await run('delete', async () => {
    emit('changed', await engine.post<GroupsState>('groups/delete', { id: props.group.id }), '')
  })
  if (done) removing.value = false
}
</script>

<template>
  <article class="n-panel raised n-bench" data-corner="tr">
    <header class="n-bench-head">
      <div class="title">
        <p class="n-label n-num">{{ group.ref }}</p>
        <h2>{{ group.name }}</h2>
        <p class="sub">
          {{
            group.auto
              ? '引擎把不同供应商的同名模型自动编成一组，成员随供应商变化。'
              : `${group.members.length} 个成员 · Agent 里以「${group.ref}」出现`
          }}
        </p>
      </div>
      <div class="actions">
        <button type="button" class="n-btn small" :disabled="!!busy" @click="copy">
          {{ group.auto ? '复制为手建路由组' : '复制' }}
        </button>
        <button
          v-if="!group.auto"
          type="button"
          class="n-btn small caution"
          :disabled="!!busy"
          @click="removing = true"
        >
          删除
        </button>
      </div>
    </header>

    <div class="n-bench-body">
      <EngineStatus :notice="notice" :failure="failure" @dismiss="dismiss" />

      <section class="n-section">
        <div class="n-section-head"><h3>成员车道</h3></div>
        <p class="n-help">
          {{
            group.auto
              ? '自动路由组的成员不能手动编排。'
              : '从上往下依次尝试；暂停的成员保留位置但不接请求。'
          }}
        </p>
        <GroupMembers
          v-model:members="form.members"
          v-model:off="form.off"
          :info="group.memberInfo ?? []"
          :state="state"
          :self="group.id"
          :readonly="group.auto"
        />
        <p v-if="advanced.length" class="n-note">
          <span
            >这个路由组还带有 {{ advanced.join('、') }}，保存时原样保留；要修改请到
            <RouterLink class="n-link" :to="`/gateway/console?view=groups`">引擎控制台</RouterLink
            >。</span
          >
        </p>
      </section>

      <form v-if="!group.auto" class="n-section" @submit.prevent="save">
        <div class="n-section-head"><h3>调度</h3></div>
        <div class="n-form-grid">
          <label class="n-form-field"
            ><span>显示名称</span><input v-model="form.name" class="n-input" maxlength="80"
          /></label>
          <label class="n-form-field"
            ><span>标识</span><input v-model="form.id" class="n-input n-num" spellcheck="false"
          /></label>
          <label class="n-form-field"
            ><span>调度策略</span
            ><select v-model="form.routing" class="n-select">
              <option v-for="item in groupRoutings" :key="item.id" :value="item.id">
                {{ item.name }}
              </option>
              <option
                v-if="!groupRoutings.some((item) => item.id === form.routing)"
                :value="form.routing"
              >
                {{ form.routing }}（由插件提供）
              </option>
            </select></label
          >
          <label v-if="form.routing === 'manual'" class="n-form-field"
            ><span>指定成员</span
            ><select v-model="form.pick" class="n-select">
              <option value="">第一个成员</option>
              <option v-for="id in form.members" :key="id" :value="id">{{ id }}</option>
            </select></label
          >
          <p class="n-help wide">
            {{ groupRoutings.find((item) => item.id === form.routing)?.help }}
          </p>
          <label class="n-form-field"
            ><span>会话保持</span
            ><select v-model="form.affinity" class="n-select">
              <option v-for="item in affinities" :key="item.id" :value="item.id">
                {{ item.name }}
              </option>
            </select></label
          >
          <label class="n-form-field"
            ><span>被限流时</span
            ><select v-model="form.sink" class="n-select">
              <option value="">跟随全局默认</option>
              <option value="sink">排到最后</option>
              <option value="keep">保持原位</option>
            </select></label
          >
          <label class="n-form-field"
            ><span>迟迟不出字</span
            ><select v-model.number="form.firstToken" class="n-select">
              <option
                v-for="item in withValue(firstTokenChoices, form.firstToken)"
                :key="item.value"
                :value="item.value"
              >
                {{ item.name }}
              </option>
            </select></label
          >
          <label class="n-form-field"
            ><span>成员全都忙</span
            ><select v-model.number="form.patience" class="n-select">
              <option
                v-for="item in withValue(patienceChoices, form.patience)"
                :key="item.value"
                :value="item.value"
              >
                {{ item.name }}
              </option>
            </select></label
          >
        </div>
        <p v-if="problem" class="n-note negative" role="alert">
          <span>{{ problem }}</span>
        </p>
        <div class="n-actions">
          <button type="submit" class="n-btn light" :disabled="!dirty || !!busy">
            {{ busy === 'save' ? '保存中…' : '保存路由组' }}
          </button>
        </div>
      </form>
    </div>
  </article>

  <Modal v-if="removing" :title="`删除「${group.name}」`" @close="removing = false">
    <p>删除后，在 Agent 里选了「{{ group.ref }}」的会改用其他模型。成员所在的供应商不受影响。</p>
    <EngineStatus :failure="failure" @dismiss="dismiss" />
    <div class="modal-actions">
      <button type="button" class="n-btn quiet" @click="removing = false">取消</button>
      <button type="button" class="n-btn caution" :disabled="!!busy" @click="remove">
        {{ busy === 'delete' ? '删除中…' : '确认删除' }}
      </button>
    </div>
  </Modal>
</template>
