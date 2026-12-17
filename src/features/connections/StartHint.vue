<script setup lang="ts">
/* 还没有任何 Agent 接入时，列表上方的一行提示：说清怎么接、模型从哪来。不占主体位置，可关闭。 */
import { computed } from 'vue'
import type { EngineAgent } from '../../types/engine'

const props = defineProps<{ agents: EngineAgent[]; served?: number }>()
const emit = defineEmits<{ dismiss: [] }>()
const models = computed(() =>
  Math.max(props.served ?? 0, ...props.agents.map((agent) => agent.models?.listed ?? 0)),
)
</script>

<template>
  <p class="n-note hint">
    <span>
      还没有 Agent 接入。打开下方任一 Agent 右侧的开关即可接入，也可以直接给它选一个引擎里的模型。
      <template v-if="models > 0">引擎里已有 {{ models }} 个可用模型；</template>
      <template v-else
        >引擎里还没有模型，先到
        <RouterLink class="n-link" to="/providers">供应商</RouterLink> 添加；</template
      >
      想按难度分流或失败改道，在
      <RouterLink class="n-link" to="/routing-groups">路由组</RouterLink> 里把模型编组。
    </span>
    <button type="button" class="n-link" @click="emit('dismiss')">知道了</button>
  </p>
</template>

<style scoped>
.hint {
  align-items: center;
}
</style>
