<script setup lang="ts">
import { reactive, ref } from 'vue'
import { engine } from '../../services/engine'
import type { GroupsState } from '../../types/engine'
import { useEngineAction } from '../../shared/engine/resource'
import EngineStatus from '../../shared/engine/EngineStatus.vue'
import GroupMembers from './GroupMembers.vue'
import { groupRoutings, groupSlug, templateNames } from './strategies'

const props = defineProps<{ state: GroupsState }>()
const emit = defineEmits<{ added: [state: GroupsState, id?: string] }>()
const { busy, failure, run, dismiss } = useEngineAction()
const form = reactive({ name: '', id: '', routing: 'order', members: [] as string[] })
const off = ref<string[]>([])
const idTouched = ref(false)

function named() {
  if (!idTouched.value) form.id = groupSlug(form.name)
}
async function create() {
  await run('create', async () => {
    const id = form.id.trim()
    if (!form.name.trim()) throw new Error('先起一个显示名称。')
    if (!/^[a-z0-9][a-z0-9.-]*$/.test(id))
      throw new Error('标识只能用小写字母、数字、点和连字符，中文名称需要手动填写标识。')
    if (props.state.groups.some((group) => group.id === id))
      throw new Error(`标识「${id}」已被其他路由组使用。`)
    if (!form.members.length) throw new Error('至少加入一个成员。')
    const state = await engine.post<GroupsState>('groups/save', {
      id,
      name: form.name.trim(),
      members: form.members,
      off: off.value,
      routing: form.routing,
    })
    emit('added', state, id)
  })
}
async function fromTemplate(kind: string) {
  await run(kind, async () => {
    const before = new Set(props.state.groups.map((group) => group.id))
    const state = await engine.post<GroupsState>('groups/template', {
      kind,
      name: templateNames[kind]?.name ?? '',
    })
    emit('added', state, state.groups.find((group) => !before.has(group.id))?.id)
  })
}
</script>

<template>
  <article class="n-panel raised n-bench" data-corner="tr">
    <header class="n-bench-head">
      <div class="title">
        <p class="n-label">NEW GROUP</p>
        <h2>新建路由组</h2>
        <p class="sub">可以从模板开始，也可以自己挑选成员。</p>
      </div>
      <div class="actions">
        <RouterLink class="n-btn small quiet" to="/routing-groups">取消</RouterLink>
      </div>
    </header>
    <div class="n-bench-body">
      <EngineStatus :failure="failure" @dismiss="dismiss" />
      <section class="n-section">
        <div class="n-section-head"><h3>从模板开始</h3></div>
        <ul class="templates">
          <li v-for="item in state.templates" :key="item.kind">
            <div>
              <b>{{ templateNames[item.kind]?.name ?? item.group.name }}</b>
              <p class="n-help">{{ templateNames[item.kind]?.help }}</p>
              <p class="n-help n-num">
                {{
                  item.group.members?.length
                    ? item.group.members.join(' → ')
                    : '现有模型还凑不齐这个模板。'
                }}
              </p>
            </div>
            <button
              type="button"
              class="n-btn small"
              :disabled="!!busy || !item.group.members?.length"
              @click="fromTemplate(item.kind)"
            >
              {{ busy === item.kind ? '创建中…' : '按此创建' }}
            </button>
          </li>
        </ul>
      </section>
      <form class="n-section" @submit.prevent="create">
        <div class="n-section-head"><h3>自己编排</h3></div>
        <div class="n-form-grid">
          <label class="n-form-field"
            ><span>显示名称</span
            ><input v-model="form.name" class="n-input" maxlength="80" @input="named"
          /></label>
          <label class="n-form-field"
            ><span>标识（Agent 里显示为 group/标识）</span
            ><input
              v-model="form.id"
              class="n-input n-num"
              spellcheck="false"
              @input="idTouched = true"
          /></label>
          <label class="n-form-field"
            ><span>调度策略</span
            ><select v-model="form.routing" class="n-select">
              <option v-for="item in groupRoutings" :key="item.id" :value="item.id">
                {{ item.name }}
              </option>
            </select></label
          >
        </div>
        <GroupMembers v-model:members="form.members" v-model:off="off" :info="[]" :state="state" />
        <div class="n-actions">
          <button type="submit" class="n-btn light" :disabled="!!busy">
            {{ busy === 'create' ? '创建中…' : '创建路由组' }}
          </button>
        </div>
      </form>
    </div>
  </article>
</template>

<style scoped>
.templates {
  margin: 0;
  padding: 0;
  border: 1px solid var(--hairline);
  list-style: none;
}
.templates li {
  display: grid;
  grid-template-columns: minmax(0, 1fr) auto;
  align-items: center;
  gap: 14px;
  padding: 12px 14px;
}
.templates li + li {
  border-top: 1px solid var(--hairline);
}
.templates b {
  font-size: 13px;
}
.night .templates .n-num {
  overflow-wrap: anywhere;
  font-size: 11px;
}
</style>
