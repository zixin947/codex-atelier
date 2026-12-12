<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { gatewayService } from '../../services/gateway'
import OriginalAgents from './OriginalAgents.vue'
import PageHeader from '../../shared/night/PageHeader.vue'
const props = defineProps<{
  view: 'agents' | 'providers' | 'routing' | 'groups' | 'gateway' | 'usage'
  title: string
  usageTab?: 'usage' | 'requests' | 'sessions' | 'context'
}>()
/* 深色画布上的四个管理页：magpie 原版界面原样嵌入，外层只加页头。
   路由页仍是浅色旧版容器，工作台由 Workbench 自带页头，两者都不在这里画页头。 */
const headers = {
  agents: { sector: '03', path: 'GATEWAY / AGENTS & MODELS', en: 'CONNECTIONS' },
  providers: { sector: '04', path: 'GATEWAY / PROVIDERS', en: 'PROVIDERS' },
  groups: { sector: '06', path: 'GATEWAY / ROUTING GROUPS', en: 'ROUTING GROUPS' },
  gateway: { sector: '07', path: 'GATEWAY / LOCAL ENDPOINT', en: 'GATEWAY' },
} as const
const header = computed(() =>
  props.view in headers ? headers[props.view as keyof typeof headers] : null,
)
const running = ref(false),
  error = ref('')
async function refresh() {
  try {
    running.value = (await gatewayService.snapshot()).runtime.state === 'running'
  } catch (e) {
    error.value = String(e)
  }
}
onMounted(refresh)
</script>

<template>
  <section v-if="header" class="n-page native-models">
    <PageHeader
      :sector="header.sector"
      :path="header.path"
      :title="title"
      :en="header.en"
      description="magpie 原版管理界面，由本机引擎提供。"
    >
      <span class="n-tag" :class="{ positive: running }">{{
        running ? '本机网关运行中' : '本机网关未运行'
      }}</span>
    </PageHeader>
    <p v-if="error" class="n-note negative" role="alert">
      <span>{{ error }}</span>
    </p>
    <OriginalAgents
      :running="running"
      :view="view"
      :title="title"
      :show-title="false"
      @changed="refresh"
    />
  </section>
  <div v-else :class="view === 'routing' ? 'page native-models-page' : 'native-models-usage'">
    <p v-if="error" role="alert">{{ error }}</p>
    <OriginalAgents
      :running="running"
      :view="view"
      :title="title"
      :usage-tab="usageTab"
      :show-title="view !== 'usage'"
      @changed="refresh"
    />
  </div>
</template>
