<script setup lang="ts">
import { ref } from 'vue'
import type { EngineProvider, ProviderKey } from '../../types/engine'
import Modal from '../../shared/components/Modal.vue'

const props = defineProps<{ provider: EngineProvider; busy: string }>()
const emit = defineEmits<{ act: [name: string, body: object, said: string] }>()
const draft = ref('')
const label = ref('')
const removing = ref<ProviderKey | null>(null)
const renaming = ref<{ id: string; name: string } | null>(null)

function add() {
  if (!draft.value.trim()) return
  emit(
    'act',
    'add',
    { id: props.provider.id, key: draft.value.trim(), name: label.value.trim() },
    '密钥已保存到本机引擎。',
  )
  draft.value = ''
  label.value = ''
}
function act(name: string, key: ProviderKey, said: string, extra: object = {}) {
  emit('act', name, { id: props.provider.id, ref: key.id, ...extra }, said)
}
function resting(key: ProviderKey) {
  if (!key.rest) return ''
  const until = new Date(key.rest.until)
  return `暂停至 ${until.toLocaleTimeString('zh-CN', { hour: '2-digit', minute: '2-digit' })}`
}
</script>

<template>
  <section class="n-section">
    <div class="n-section-head"><h3>在用顺序</h3></div>
    <div v-if="provider.account" class="logins">
      <p class="n-help">
        {{ provider.account.agentName }}
        通过账号登录，没有 API 密钥。账号的登录与切换在「账号与额度」或引擎控制台处理。
      </p>
      <ul v-if="provider.account.logins?.length" class="keys">
        <li v-for="login in provider.account.logins" :key="login.user">
          <span class="n-num">{{ login.user }}</span>
          <span class="n-tag">{{ login.plan || '已登录' }}</span>
        </li>
      </ul>
    </div>
    <template v-else>
      <ul v-if="provider.keyList?.length" class="keys">
        <li v-for="key in provider.keyList" :key="key.id" :class="{ off: !key.on }">
          <form
            v-if="renaming?.id === key.id"
            class="rename"
            @submit.prevent="
              (act('rename', key, '已改名。', { name: renaming!.name.trim() }), (renaming = null))
            "
          >
            <input v-model="renaming.name" class="n-input" aria-label="密钥备注" maxlength="60" />
            <button type="submit" class="n-btn small">保存</button>
          </form>
          <div v-else class="who">
            <span class="n-num">{{ key.masked }}</span>
            <span class="note">{{ key.name || '未备注' }}</span>
          </div>
          <span v-if="key.rest" class="n-tag caution" :title="key.rest.error">{{
            resting(key)
          }}</span>
          <span v-else-if="key.active" class="n-tag positive">首选</span>
          <span v-else-if="!key.on" class="n-tag">已停用</span>
          <span class="tools">
            <button
              v-if="!key.active && key.on"
              type="button"
              class="n-link"
              :disabled="!!busy"
              @click="act('use', key, '已设为首选。')"
            >
              设为首选
            </button>
            <button
              type="button"
              class="n-link"
              :disabled="!!busy"
              @click="renaming = { id: key.id, name: key.name ?? '' }"
            >
              备注
            </button>
            <button
              type="button"
              class="n-link"
              :disabled="!!busy"
              @click="act(key.on ? 'off' : 'on', key, key.on ? '已停用这把密钥。' : '已启用。')"
            >
              {{ key.on ? '停用' : '启用' }}
            </button>
            <button type="button" class="n-link" :disabled="!!busy" @click="removing = key">
              移除
            </button>
          </span>
        </li>
      </ul>
      <p v-else class="n-help">
        {{ provider.key.optional ? '这家供应商可以不填密钥。' : '还没有密钥，请求会被上游拒绝。' }}
      </p>
      <form class="add" @submit.prevent="add">
        <input
          v-model="draft"
          class="n-input n-num"
          type="password"
          autocomplete="off"
          placeholder="粘贴新的 API 密钥"
          aria-label="新的 API 密钥"
        />
        <input v-model="label" class="n-input" placeholder="备注（可选）" aria-label="密钥备注" />
        <button type="submit" class="n-btn light" :disabled="!draft.trim() || !!busy">
          添加密钥
        </button>
      </form>
      <p v-if="provider.keysUrl" class="n-help">
        密钥在供应商控制台创建：<span class="n-num">{{ provider.keysUrl }}</span>
      </p>
    </template>
  </section>

  <Modal v-if="removing" title="移除密钥" @close="removing = null">
    <p>
      从本机引擎移除 <span class="n-num">{{ removing.masked }}</span
      >。供应商那边的密钥不受影响。
    </p>
    <div class="modal-actions">
      <button type="button" class="n-btn quiet" @click="removing = null">取消</button>
      <button
        type="button"
        class="n-btn caution"
        :disabled="!!busy"
        @click="(act('remove', removing!, '已移除密钥。'), (removing = null))"
      >
        移除
      </button>
    </div>
  </Modal>
</template>

<style scoped>
.keys {
  margin: 0;
  padding: 0;
  border: 1px solid var(--hairline);
  list-style: none;
  counter-reset: key;
}
.keys li {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px 14px;
  padding: 10px 14px;
  font-size: 12px;
  counter-increment: key;
}
.keys li::before {
  content: counter(key, decimal-leading-zero);
  color: var(--faint);
  font: 11px var(--font-data);
}
.keys li + li {
  border-top: 1px solid var(--hairline);
}
.keys li.off .who {
  color: var(--faint);
}
.who {
  flex: 1 1 200px;
  min-width: 0;
}
.who .note {
  margin-left: 10px;
  color: var(--muted);
}
.rename {
  display: flex;
  flex: 1 1 240px;
  gap: 8px;
}
.rename input {
  flex: 1;
  height: 30px;
}
.tools {
  display: flex;
  gap: 14px;
}
.add {
  display: grid;
  grid-template-columns: minmax(0, 2fr) minmax(0, 1fr) auto;
  gap: 8px;
}
@media (max-width: 720px) {
  .add {
    grid-template-columns: minmax(0, 1fr);
  }
}
</style>
