<script setup lang="ts">
import { ref } from 'vue'
import { engine } from '../../services/engine'
import type { CallerKey, CallerKeysState } from '../../types/engine'
import { useEngineAction, useEngineResource } from '../../shared/engine/resource'
import EngineStatus from '../../shared/engine/EngineStatus.vue'
import Modal from '../../shared/components/Modal.vue'

const { data, error, loading, reload, accept } = useEngineResource(() =>
  engine.get<CallerKeysState>('caller-keys'),
)
const { busy, notice, failure, run, dismiss } = useEngineAction()
const name = ref('')
const secret = ref('')
const removing = ref<CallerKey | null>(null)

async function act(action: string, body: object, said = '') {
  return run(action, async () => {
    const state = await engine.post<CallerKeysState>(`caller-keys/${action}`, body)
    accept(state)
    return said
  })
}
async function add() {
  await run('add-key', async () => {
    const state = await engine.post<CallerKeysState>('caller-keys/add-key', {
      name: name.value.trim(),
    })
    accept(state)
    secret.value = state.secret ?? ''
    name.value = ''
  })
}
async function copy(key: CallerKey) {
  await run('copy-key', async () => {
    const state = await engine.post<CallerKeysState>('caller-keys/copy-key', { key: key.id })
    await navigator.clipboard.writeText(state.secret ?? '')
    return `已复制「${key.name}」的密钥。`
  })
}
async function remove() {
  if (await act('remove-key', { key: removing.value!.id }, '已删除调用密钥。'))
    removing.value = null
}
</script>

<template>
  <section class="n-panel keys">
    <header class="head">
      <p class="n-label">CALLER KEYS · 调用密钥</p>
      <p class="n-help">客户端连接网关时出示的密钥，可随时停用或删除。</p>
    </header>
    <div class="body">
      <EngineStatus
        :loading="loading"
        :error="error"
        :empty="!data"
        :notice="notice"
        :failure="failure"
        @retry="reload"
        @dismiss="dismiss"
      />
      <p v-if="secret" class="n-note caution">
        <span
          >新密钥只显示这一次：<b class="n-num">{{ secret }}</b></span
        >
        <button type="button" class="n-link" @click="secret = ''">关闭</button>
      </p>
      <ul v-if="data?.keys.length" class="list">
        <li v-for="key in data.keys" :key="key.id" :class="{ off: key.off }">
          <div class="who">
            <b>{{ key.lan ? '默认密钥' : key.name }}</b>
            <small class="n-num">{{ key.masked }}</small>
          </div>
          <span v-if="key.off" class="n-tag">已停用</span>
          <span v-else-if="key.models?.length" class="n-tag"
            >限 {{ key.models.length }} 个模型</span
          >
          <span class="tools">
            <button type="button" class="n-link" :disabled="!!busy" @click="copy(key)">复制</button>
            <button
              type="button"
              class="n-link"
              :disabled="!!busy"
              @click="
                act(
                  key.off ? 'on-key' : 'off-key',
                  { key: key.id },
                  key.off ? '已启用。' : '已停用。',
                )
              "
            >
              {{ key.off ? '启用' : '停用' }}
            </button>
            <button type="button" class="n-link" :disabled="!!busy" @click="removing = key">
              删除
            </button>
          </span>
        </li>
      </ul>
      <p v-else-if="data" class="n-help">还没有调用密钥。</p>
      <form class="add" @submit.prevent="add">
        <input
          v-model="name"
          class="n-input"
          maxlength="120"
          placeholder="新密钥的用途，例如 平板上的客户端"
          aria-label="新密钥名称"
        />
        <button type="submit" class="n-btn light" :disabled="!name.trim() || !!busy">生成</button>
      </form>
    </div>
  </section>

  <Modal v-if="removing" title="删除调用密钥" @close="removing = null">
    <p>
      删除「{{
        removing.lan ? '默认密钥' : removing.name
      }}」后，正在使用它的客户端会立即无法连接网关。
    </p>
    <div class="modal-actions">
      <button type="button" class="n-btn quiet" @click="removing = null">取消</button>
      <button type="button" class="n-btn caution" :disabled="!!busy" @click="remove">删除</button>
    </div>
  </Modal>
</template>

<style scoped>
.head {
  padding: 16px 18px 12px;
  border-bottom: 1px solid var(--hairline);
}
.head .n-help {
  margin-top: 6px;
}
.body {
  display: flex;
  flex-direction: column;
  gap: 12px;
  padding: 14px 18px 18px;
}
.list {
  margin: 0;
  padding: 0;
  border: 1px solid var(--hairline);
  list-style: none;
}
.list li {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px 12px;
  padding: 10px 12px;
}
.list li + li {
  border-top: 1px solid var(--hairline);
}
.list li.off .who b {
  color: var(--faint);
}
.who {
  flex: 1 1 140px;
  min-width: 0;
}
.who b {
  display: block;
  font-size: 13px;
}
.who small {
  color: var(--muted);
  font-size: 11px;
}
.tools {
  display: flex;
  gap: 12px;
  font-size: 12px;
}
.add {
  display: flex;
  gap: 8px;
}
.add input {
  flex: 1;
  min-width: 0;
}
b.n-num {
  overflow-wrap: anywhere;
}
</style>
