<script setup lang="ts">
/* 接入确认：写入 Agent 配置前先说清改哪个文件、改什么。
   直接点开关走引擎的 connect；在未接入的 Agent 上选了模型，则走 set（引擎会顺带接入）。 */
import { computed } from 'vue'
import { engine } from '../../services/engine'
import type { AgentField, AgentsState, EngineAgent } from '../../types/engine'
import { useEngineAction } from '../../shared/engine/resource'
import EngineStatus from '../../shared/engine/EngineStatus.vue'
import Modal from '../../shared/components/Modal.vue'

const props = defineProps<{
  agent: EngineAgent
  pick?: { field: AgentField; value: string } | null
}>()
const emit = defineEmits<{ done: [state: AgentsState, message: string]; close: [] }>()
const { busy, failure, run, dismiss } = useEngineAction()
const encoded = computed(() => encodeURIComponent(props.agent.id))
const option = computed(() =>
  props.pick?.field.options?.find((item) => item.value === props.pick!.value),
)
const picked = computed(() => (props.pick ? (option.value?.label ?? props.pick.value) : ''))
/* 选的是 Agent 自带的模型：只改它自己的配置，不接入网关。 */
const own = computed(() => !!props.pick && !option.value?.ref)

async function confirm() {
  const result: { state?: AgentsState } = {}
  const ok = await run('connect', async () => {
    result.state = props.pick
      ? await engine.post<AgentsState>('set', {
          agent: props.agent.id,
          field: props.pick.field.key,
          value: props.pick.value,
        })
      : await engine.post<AgentsState>(`agents/connect/${encoded.value}`)
  })
  if (ok && result.state)
    emit(
      'done',
      result.state,
      own.value
        ? `已把 ${props.agent.name} 的主模型改为 ${picked.value}。`
        : picked.value
          ? `${props.agent.name} 已接入本机网关，主模型改为 ${picked.value}。`
          : `${props.agent.name} 已接入本机网关。`,
    )
}
</script>

<template>
  <Modal
    :title="own ? `修改 ${agent.name} 的主模型` : `接入 ${agent.name}`"
    :close-disabled="busy === 'connect'"
    @close="emit('close')"
  >
    <template v-if="own">
      <p>
        引擎会把 <span class="n-num">{{ agent.path }}</span> 里的主模型改为 <b>{{ picked }}</b
        >。这是 {{ agent.name }} 自带的模型，请求不经过本机网关。
      </p>
      <p class="muted">已打开的 {{ agent.name }} 需要重新打开才会读取新配置。</p>
    </template>
    <p v-else>
      引擎会改写 <span class="n-num">{{ agent.path }}</span
      >：把请求地址指向本机网关，写入引擎的模型列表与访问凭据<template v-if="picked"
        >，并把主模型设为 <b>{{ picked }}</b></template
      >。
    </p>
    <p v-if="!own" class="muted">
      改写前的原值由引擎记录，断开时撤回；能演算时会先列出要恢复的改动。已打开的
      {{ agent.name }} 需要重新打开才会读取新配置。
    </p>
    <EngineStatus :failure="failure" @dismiss="dismiss" />
    <div class="modal-actions">
      <button
        type="button"
        class="n-btn quiet"
        :disabled="busy === 'connect'"
        @click="emit('close')"
      >
        取消
      </button>
      <button type="button" class="n-btn light" :disabled="!!busy" @click="confirm">
        {{ busy === 'connect' ? '写入中…' : own ? '修改' : '接入' }}
      </button>
    </div>
  </Modal>
</template>
