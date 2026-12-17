<script setup lang="ts">
/* 引擎控制台：嵌入引擎自带的完整管理页，承接 Atelier 页面没有覆盖的高级设置。
   地址只由白名单参数拼出；进入时确认引擎可用，失败停在错误态等用户重试。 */
import { computed, onMounted, onUnmounted, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { ensureEngine, messageOf } from '../../services/engine'
import PageHeader from '../../shared/night/PageHeader.vue'
import EngineStatus from '../../shared/engine/EngineStatus.vue'

const route = useRoute()
const router = useRouter()
const ready = ref(false)
const loading = ref(false)
const error = ref('')
let alive = true

const address = computed(() => {
  const query = new URLSearchParams()
  const view = route.query.view
  query.set('view', typeof view === 'string' && /^[a-z-]+$/.test(view) ? view : 'agents')
  for (const key of ['tab', 'edit'] as const) {
    const value = route.query[key]
    if (typeof value === 'string' && value) query.set(key, value)
  }
  if (route.query.scope === 'chatgpt') query.set('atelierUsage', 'chatgpt')
  return `magpie://localhost/?${query}`
})

async function open() {
  loading.value = true
  error.value = ''
  try {
    await ensureEngine()
    if (alive) ready.value = true
  } catch (e) {
    if (alive) error.value = messageOf(e)
  } finally {
    if (alive) loading.value = false
  }
}
onMounted(open)
onUnmounted(() => {
  alive = false
})
</script>

<template>
  <section class="n-page engine-console">
    <PageHeader
      sector="07"
      path="ROUTING / ENGINE CONSOLE"
      title="引擎控制台"
      en="ENGINE CONSOLE"
      description="路由引擎自带的完整管理界面，用于 Atelier 页面没有覆盖的高级设置。这里的改动与 Atelier 页面共用同一份引擎配置。"
    >
      <button type="button" class="n-btn" @click="router.back()">返回</button>
    </PageHeader>
    <EngineStatus :loading="loading" :error="error" :empty="!ready" @retry="open" />
    <iframe
      v-if="ready"
      :key="address"
      :src="address"
      title="引擎控制台"
      referrerpolicy="no-referrer"
    />
  </section>
</template>

<style scoped>
iframe {
  display: block;
  width: 100%;
  height: max(640px, calc(100vh - 210px));
  border: 1px solid var(--hairline);
  background: var(--canvas);
}
</style>
