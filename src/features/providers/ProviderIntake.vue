<script setup lang="ts">
import { ref } from 'vue'
import type { ProviderPreset, ProvidersState } from '../../types/engine'
import IntakeCatalog from './IntakeCatalog.vue'
import IntakeCustom from './IntakeCustom.vue'
import IntakeImport from './IntakeImport.vue'
import IntakeSignIn from './IntakeSignIn.vue'

defineProps<{ presets: ProviderPreset[] }>()
const emit = defineEmits<{ added: [state: ProvidersState, id?: string] }>()
const ways = [
  { id: 'catalog', label: '供应商目录' },
  { id: 'custom', label: '自定义接口' },
  { id: 'signin', label: '订阅登录' },
  { id: 'import', label: '导入本机应用配置' },
] as const
const way = ref<(typeof ways)[number]['id']>('catalog')
const added = (state: ProvidersState, id?: string) => emit('added', state, id)
</script>

<template>
  <article class="n-panel raised n-bench" data-corner="tr">
    <header class="n-bench-head">
      <div class="title">
        <p class="n-label">NEW UPSTREAM</p>
        <h2>接入供应商</h2>
        <p class="sub">密钥只保存在本机引擎的数据目录，不会写进 Codex 配置。</p>
      </div>
      <div class="actions">
        <RouterLink class="n-btn small quiet" to="/providers">取消</RouterLink>
      </div>
    </header>
    <nav class="n-tabs" aria-label="接入方式">
      <button
        v-for="item in ways"
        :key="item.id"
        type="button"
        :aria-selected="way === item.id"
        @click="way = item.id"
      >
        {{ item.label }}
      </button>
    </nav>
    <div class="n-bench-body">
      <IntakeCatalog v-if="way === 'catalog'" :presets="presets" @added="added" />
      <IntakeCustom v-else-if="way === 'custom'" @added="added" />
      <IntakeSignIn v-else-if="way === 'signin'" @added="added" />
      <IntakeImport v-else @added="added" />
    </div>
  </article>
</template>
