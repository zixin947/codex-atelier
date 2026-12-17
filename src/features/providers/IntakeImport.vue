<script setup lang="ts">
import { computed, ref } from 'vue'
import { engine } from '../../services/engine'
import type { ProvidersState } from '../../types/engine'
import { useEngineAction, useEngineResource } from '../../shared/engine/resource'
import EngineStatus from '../../shared/engine/EngineStatus.vue'

const emit = defineEmits<{ added: [state: ProvidersState, id?: string] }>()

interface Source {
  id: string
  name: string
  path: string
  found: boolean
  error?: string
  items: {
    ref: string
    from?: string
    provider: { name: string; chat?: string; responses?: string; anthropic?: string; key?: string }
    status: 'new' | 'same' | 'taken'
    keyOf?: string
    skip?: string
  }[]
}
const { data, error, loading, reload } = useEngineResource(() => engine.get<Source[]>('importapps'))
const { busy, failure, run, dismiss } = useEngineAction()
const picked = ref(new Set<string>())
const sources = computed(() => data.value?.filter((source) => source.found) ?? [])

function toggle(id: string) {
  const next = new Set(picked.value)
  if (!next.delete(id)) next.add(id)
  picked.value = next
}
async function submit() {
  await run('import', async () => {
    const picks = sources.value.flatMap((source) =>
      source.items
        .filter((item) => picked.value.has(`${source.id}/${item.ref}`))
        /* 同一地址已有供应商时并入它的密钥列表，否则新增一条，从不覆盖现有供应商。 */
        .map((item) => ({ source: source.id, ref: item.ref, mode: item.keyOf ? 'key' : 'add' })),
    )
    const reply = await engine.post<{ added: string[]; state: ProvidersState }>('importapps', {
      picks,
    })
    emit('added', reply.state, reply.added[0])
  })
}
</script>

<template>
  <section class="n-section">
    <p class="n-help">只读取这些应用的本机配置来列出供应商；点「导入所选」之前不写入任何内容。</p>
    <EngineStatus
      :loading="loading"
      :empty="!data"
      :error="error"
      :failure="failure"
      @retry="reload"
      @dismiss="dismiss"
    />
    <div v-for="source in sources" :key="source.id" class="source">
      <div class="n-section-head">
        <h3>{{ source.name }}</h3>
        <span class="n-num path">{{ source.path }}</span>
      </div>
      <p v-if="source.error" class="n-note caution">
        <span>读取失败：{{ source.error }}</span>
      </p>
      <p v-else-if="!source.items.length" class="n-help">没有可导入的供应商。</p>
      <label v-for="item in source.items" :key="item.ref" class="n-check">
        <input
          type="checkbox"
          :checked="picked.has(`${source.id}/${item.ref}`)"
          :disabled="!!item.skip || item.status === 'same'"
          @change="toggle(`${source.id}/${item.ref}`)"
        />
        <span>
          {{ item.provider.name }}
          <small class="n-num">{{
            item.provider.responses || item.provider.chat || item.provider.anthropic
          }}</small>
          <small v-if="item.skip">无法导入：{{ item.skip }}</small>
          <small v-else-if="item.status === 'same'">已接入</small>
          <small v-else-if="item.keyOf">会作为一把新密钥并入「{{ item.keyOf }}」</small>
        </span>
      </label>
    </div>
    <p v-if="data && !sources.length" class="n-empty">没有发现受支持的应用配置。</p>
    <div class="n-actions">
      <button type="button" class="n-btn light" :disabled="!picked.size || !!busy" @click="submit">
        {{ busy ? '导入中…' : `导入所选（${picked.size}）` }}
      </button>
    </div>
  </section>
</template>

<style scoped>
.source {
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding: 12px 14px;
  border: 1px solid var(--hairline);
  background: var(--inset);
}
.path,
small {
  color: var(--muted);
  font-size: 11px;
  overflow-wrap: anywhere;
}
small {
  display: block;
}
</style>
