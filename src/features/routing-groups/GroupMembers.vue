<script setup lang="ts">
/* 成员编排：编号车道，可启停、排序、移除，并从可用模型里加入新成员。 */
import { computed, ref } from 'vue'
import type { GroupMember, GroupsState } from '../../types/engine'
import Icon from '../../shared/components/Icon.vue'

const props = defineProps<{
  members: string[]
  off: string[]
  info: GroupMember[]
  state: GroupsState
  self?: string
  readonly?: boolean
}>()
const emit = defineEmits<{ 'update:members': [string[]]; 'update:off': [string[]] }>()
const adding = ref('')

const rows = computed(() =>
  props.members.map((id) => {
    const info = props.info.find((item) => item.id === id)
    const model = props.state.models?.find((item) => item.id === id)
    const group = id.startsWith('group/')
      ? props.state.groups.find((item) => item.ref === id)
      : undefined
    return {
      id,
      title: group?.name ?? model?.name ?? info?.model ?? id.split('/').slice(1).join('/'),
      source: group ? '路由组' : (model?.providerName ?? info?.name ?? id.split('/')[0]),
      ready: info ? info.ready && !info.providerOff : !!model || !!group,
      off: props.off.includes(id),
    }
  }),
)
const choices = computed(() => [
  ...(props.state.models ?? [])
    .filter((model) => !props.members.includes(model.id))
    .map((model) => ({ id: model.id, label: `${model.providerName} · ${model.name}` })),
  ...props.state.groups
    .filter((group) => group.id !== props.self && !props.members.includes(group.ref))
    .map((group) => ({ id: group.ref, label: `路由组 · ${group.name}` })),
])
function move(index: number, step: number) {
  const next = [...props.members]
  const [id] = next.splice(index, 1)
  next.splice(index + step, 0, id!)
  emit('update:members', next)
}
function remove(id: string) {
  emit(
    'update:members',
    props.members.filter((item) => item !== id),
  )
  emit(
    'update:off',
    props.off.filter((item) => item !== id),
  )
}
function toggle(id: string) {
  emit(
    'update:off',
    props.off.includes(id) ? props.off.filter((item) => item !== id) : [...props.off, id],
  )
}
function add() {
  if (!adding.value) return
  emit('update:members', [...props.members, adding.value])
  adding.value = ''
}
</script>

<template>
  <ol class="lanes">
    <li v-for="(row, index) in rows" :key="row.id" :class="{ off: row.off, bad: !row.ready }">
      <span class="no n-num">{{ String(index + 1).padStart(2, '0') }}</span>
      <span class="what">
        <b>{{ row.title }}</b>
        <small
          >{{ row.source }}<template v-if="!row.ready"> · 当前不可用</template
          ><template v-if="row.off"> · 已暂停</template></small
        >
      </span>
      <span v-if="!readonly" class="tools">
        <button
          type="button"
          class="n-btn small icon"
          :aria-label="`上移 ${row.title}`"
          :disabled="index === 0"
          @click="move(index, -1)"
        >
          <Icon name="chevron" :size="12" class="up" />
        </button>
        <button
          type="button"
          class="n-btn small icon"
          :aria-label="`下移 ${row.title}`"
          :disabled="index === rows.length - 1"
          @click="move(index, 1)"
        >
          <Icon name="chevron" :size="12" class="down" />
        </button>
        <button type="button" class="n-btn small" @click="toggle(row.id)">
          {{ row.off ? '恢复' : '暂停' }}
        </button>
        <button
          type="button"
          class="n-btn small icon quiet"
          :aria-label="`移除 ${row.title}`"
          @click="remove(row.id)"
        >
          <Icon name="close" :size="12" />
        </button>
      </span>
    </li>
    <li v-if="!rows.length" class="empty">还没有成员。</li>
  </ol>
  <form v-if="!readonly" class="add" @submit.prevent="add">
    <select v-model="adding" class="n-select" aria-label="加入成员">
      <option value="" disabled>选择要加入的模型或路由组</option>
      <option v-for="choice in choices" :key="choice.id" :value="choice.id">
        {{ choice.label }}
      </option>
    </select>
    <button type="submit" class="n-btn" :disabled="!adding">加入</button>
  </form>
</template>

<style scoped>
.lanes {
  margin: 0;
  padding: 0;
  border: 1px solid var(--hairline);
  list-style: none;
}
.lanes li {
  display: grid;
  grid-template-columns: 40px minmax(0, 1fr) auto;
  align-items: center;
  gap: 12px;
  min-height: 52px;
  padding: 6px 12px 6px 0;
  border-left: 3px solid var(--signal);
}
.lanes li + li {
  border-top: 1px solid var(--hairline);
}
.lanes li.off {
  border-left-color: var(--rule);
}
.lanes li.off .what b {
  color: var(--faint);
}
.lanes li.bad {
  border-left-color: var(--caution);
}
.lanes li.empty {
  display: block;
  padding: 16px;
  border-left-color: var(--rule);
  color: var(--muted);
  font-size: 12px;
}
.no {
  color: var(--muted);
  font-size: 12px;
  text-align: center;
}
.what {
  min-width: 0;
}
.what b,
.what small {
  display: block;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.what b {
  font-size: 13px;
}
.what small {
  color: var(--muted);
  font-size: 11px;
}
.bad .what small {
  color: var(--caution);
}
.tools {
  display: flex;
  gap: 6px;
}
.up {
  transform: rotate(-90deg);
}
.down {
  transform: rotate(90deg);
}
.add {
  display: flex;
  gap: 8px;
}
.add select {
  flex: 1;
}
</style>
