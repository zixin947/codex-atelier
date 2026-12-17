<script setup lang="ts">
import { computed } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { engine } from '../../services/engine'
import type { GroupsState } from '../../types/engine'
import { useEngineResource } from '../../shared/engine/resource'
import EngineStatus from '../../shared/engine/EngineStatus.vue'
import PageHeader from '../../shared/night/PageHeader.vue'
import Readouts, { type Readout } from '../../shared/night/Readouts.vue'
import Icon from '../../shared/components/Icon.vue'
import GroupBench from './GroupBench.vue'
import GroupDefaults from './GroupDefaults.vue'
import GroupIntake from './GroupIntake.vue'
import { groupRoutings } from './strategies'

const route = useRoute()
const router = useRouter()
const { data, error, loading, reload, accept } = useEngineResource(() =>
  engine.get<GroupsState>('groups'),
)
const groups = computed(() => data.value?.groups ?? [])
const own = computed(() => groups.value.filter((group) => !group.auto))
const found = computed(() => groups.value.filter((group) => group.auto))
const intake = computed(() => route.query.new !== undefined)
const selected = computed(
  () =>
    groups.value.find((group) => group.id === route.query.id) ?? own.value[0] ?? groups.value[0],
)
const readouts = computed<Readout[]>(() => {
  const notReady = groups.value.filter((group) => !group.ready).length
  return [
    {
      label: 'GROUPS · 路由组',
      value: String(groups.value.length),
      tone: 'signal',
      hint: `手建 ${own.value.length} · 自动 ${found.value.length}`,
    },
    {
      label: 'MEMBERS · 成员',
      value: String(groups.value.reduce((sum, group) => sum + group.members.length, 0)),
      hint: '所有路由组的成员合计',
    },
    {
      label: 'MODELS · 可编入模型',
      value: String(data.value?.models?.length ?? 0),
      hint: '来自已启用的供应商',
    },
    {
      label: 'ATTENTION · 不可用',
      value: String(notReady),
      hint: notReady ? '没有任何可用成员' : '每个路由组都有可用成员',
      tone: notReady ? 'caution' : undefined,
    },
  ]
})
const strategyName = (id?: string) =>
  groupRoutings.find((item) => item.id === (id ?? ''))?.name ?? id ?? '智能'
function open(id: string) {
  void router.replace({ path: '/routing-groups', query: { id } })
}
function adopt(state: GroupsState, id?: string) {
  accept(state)
  if (id !== undefined) open(id)
}
</script>

<template>
  <section class="n-page routing-groups">
    <PageHeader
      sector="06"
      path="ROUTING / GROUP LANES"
      title="路由组"
      en="ROUTING GROUPS"
      description="把多家供应商的模型编成一个可选模型，按策略分配请求、出错时自动接替。"
    >
      <button
        v-if="data"
        type="button"
        class="n-btn primary"
        :disabled="intake"
        @click="router.replace({ path: '/routing-groups', query: { new: '' } })"
      >
        <Icon name="plus" :size="14" />新建路由组
      </button>
    </PageHeader>

    <EngineStatus :loading="loading" :error="error" :empty="!data" @retry="reload" />

    <template v-if="data">
      <Readouts :items="readouts" />
      <div class="n-bay">
        <div class="side">
          <nav class="n-panel n-rack" aria-label="路由组列表">
            <div class="n-rack-head">
              <p class="n-label">MANUAL · {{ own.length }}</p>
            </div>
            <ul v-if="own.length" class="n-rack-list">
              <li v-for="group in own" :key="group.id">
                <button
                  type="button"
                  class="n-rack-row"
                  :aria-current="!intake && selected?.id === group.id"
                  @click="open(group.id)"
                >
                  <span class="lane n-num">{{ group.members.length }}</span>
                  <span>
                    <span class="name">{{ group.name }}</span>
                    <span class="sub n-num">{{ group.ref }}</span>
                  </span>
                  <span class="tail" :class="{ attention: !group.ready }">{{
                    group.ready ? strategyName(group.routing) : '不可用'
                  }}</span>
                </button>
              </li>
            </ul>
            <p v-else class="n-help pad">还没有手建的路由组。</p>
            <template v-if="found.length">
              <div class="n-rack-head found">
                <p class="n-label">AUTO · 同名模型自动成组</p>
              </div>
              <ul class="n-rack-list">
                <li v-for="group in found" :key="group.id">
                  <button
                    type="button"
                    class="n-rack-row"
                    :aria-current="!intake && selected?.id === group.id"
                    @click="open(group.id)"
                  >
                    <span class="lane n-num auto">{{ group.members.length }}</span>
                    <span>
                      <span class="name">{{ group.name }}</span>
                      <span class="sub n-num">{{ group.ref }}</span>
                    </span>
                    <span class="tail">自动</span>
                  </button>
                </li>
              </ul>
            </template>
          </nav>
          <GroupDefaults :state="data" @changed="accept" />
        </div>
        <GroupIntake v-if="intake || !selected" :state="data" @added="adopt" />
        <GroupBench v-else :key="selected.id" :group="selected" :state="data" @changed="adopt" />
      </div>
    </template>
  </section>
</template>

<style scoped>
.side {
  display: flex;
  flex-direction: column;
  gap: 16px;
  min-width: 0;
}
.lane {
  display: inline-grid;
  place-items: center;
  width: 32px;
  height: 32px;
  border: 1px solid var(--signal);
  color: var(--signal);
  font-size: 13px;
  font-weight: 600;
}
.lane.auto {
  border-color: var(--rule);
  color: var(--muted);
}
.attention {
  color: var(--caution);
}
.found {
  border-top: 1px solid var(--hairline);
}
.pad {
  padding: 12px;
}
</style>
