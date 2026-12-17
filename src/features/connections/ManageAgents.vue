<script setup lang="ts">
/* 批量隐藏或取消隐藏 Agent：只改本页列表的排列，不碰 Agent 的接入与配置。 */
import { computed, ref } from 'vue'
import type { EngineAgent } from '../../types/engine'
import Modal from '../../shared/components/Modal.vue'
import Monogram from '../../shared/night/Monogram.vue'
import { inUse } from './agentFields'

const props = defineProps<{ agents: EngineAgent[]; hidden: string[]; saving: boolean }>()
const emit = defineEmits<{ save: [hidden: string[]]; close: [] }>()
const query = ref('')
const selected = ref(new Set<string>())

const matching = computed(() => {
  const words = query.value.trim().toLocaleLowerCase()
  return props.agents.filter((agent) =>
    `${agent.name} ${agent.id}`.toLocaleLowerCase().includes(words),
  )
})
const hiddenSet = computed(() => new Set(props.hidden))
const canHide = computed(() => [...selected.value].some((id) => !hiddenSet.value.has(id)))
const canShow = computed(() => [...selected.value].some((id) => hiddenSet.value.has(id)))

function toggle(id: string, on: boolean) {
  const next = new Set(selected.value)
  if (on) next.add(id)
  else next.delete(id)
  selected.value = next
}
function selectWhere(test: (agent: EngineAgent) => boolean) {
  selected.value = new Set(matching.value.filter(test).map((agent) => agent.id))
}
function save(hide: boolean) {
  const next = new Set(props.hidden)
  for (const id of selected.value) {
    if (hide) next.add(id)
    else next.delete(id)
  }
  emit('save', [...next])
}
</script>

<template>
  <Modal title="管理 Agent 列表" :close-disabled="saving" @close="emit('close')">
    <p class="muted">隐藏只影响这一页的列表，不改变 Agent 的接入状态和配置。</p>
    <input
      v-model="query"
      class="n-input search"
      type="search"
      placeholder="搜索 Agent"
      aria-label="搜索 Agent"
    />
    <div class="quick">
      <button type="button" class="n-link" @click="selectWhere(() => true)">选中搜索结果</button>
      <button type="button" class="n-link" @click="selectWhere((a) => !inUse(a))">
        选中未接入的
      </button>
      <button type="button" class="n-link" @click="selected = new Set()">清空选择</button>
      <span class="count n-num">已选 {{ selected.size }}</span>
    </div>
    <ul class="rows">
      <li v-for="agent in matching" :key="agent.id">
        <label>
          <input
            type="checkbox"
            class="n-check"
            :checked="selected.has(agent.id)"
            @change="toggle(agent.id, ($event.target as HTMLInputElement).checked)"
          />
          <Monogram :name="agent.name" :tone="agent.wired ? 'signal' : undefined" />
          <span class="name">{{ agent.name }}</span>
          <span class="state">{{
            hiddenSet.has(agent.id) ? '已隐藏' : inUse(agent) ? '已接入' : '显示中'
          }}</span>
        </label>
      </li>
      <li v-if="!matching.length" class="empty">没有匹配的 Agent。</li>
    </ul>
    <div class="modal-actions">
      <button type="button" class="n-btn quiet" :disabled="saving || !canShow" @click="save(false)">
        取消隐藏所选
      </button>
      <button type="button" class="n-btn quiet" :disabled="saving || !canHide" @click="save(true)">
        隐藏所选
      </button>
      <button type="button" class="n-btn light" :disabled="saving" @click="emit('close')">
        完成
      </button>
    </div>
  </Modal>
</template>

<style scoped>
.search {
  width: 100%;
  margin-top: 10px;
}
.quick {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 6px 14px;
  margin: 10px 0 6px;
  font-size: 12px;
}
.count {
  margin-left: auto;
  color: var(--muted);
  font-size: 11px;
}
.rows {
  max-height: 340px;
  margin: 0;
  padding: 0;
  overflow-y: auto;
  list-style: none;
  border: 1px solid var(--hairline);
}
.rows li + li {
  border-top: 1px solid var(--hairline);
}
.rows label {
  display: grid;
  grid-template-columns: auto 32px minmax(0, 1fr) auto;
  gap: 10px;
  align-items: center;
  padding: 8px 10px;
  cursor: pointer;
}
.name {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-size: 13px;
}
.state {
  color: var(--muted);
  font-size: 11px;
}
.empty {
  padding: 12px;
  color: var(--muted);
  font-size: 12px;
}
</style>
