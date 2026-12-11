<script setup lang="ts">
import { computed } from 'vue'
import { useRoute } from 'vue-router'
import { nav } from '../../app/navigation'
import RailIcon, { type RailGlyph } from './RailIcon.vue'

/* 内页的窄图标侧栏。条目、顺序与环形 HUD 共用 navigation.ts，这里只按环上的
   位置分三组（左翼 4 / 中枢 2 / 右翼 5），不改变下标对应关系。 */
const props = defineProps<{ autoRefresh: string }>()
const emit = defineEmits<{ home: []; settings: [] }>()
const route = useRoute()

const glyphs: Record<string, RailGlyph> = {
  '/': 'overview',
  '/accounts': 'account',
  '/connections': 'model',
  '/providers': 'provider',
  '/routing': 'route',
  '/routing-groups': 'groups',
  '/gateway': 'gateway',
  '/plugins': 'plugin',
  '/threads': 'threads',
  '/desktop-pets': 'pet',
  '/maintenance': 'maintenance',
}
const groups = [nav.slice(0, 4), nav.slice(4, 6), nav.slice(6)]

function isActive(path: string) {
  if (path === '/') return route.path === '/' || route.path.startsWith('/workbench/')
  return route.path === path || route.path.startsWith(`${path}/`)
}
const refreshLabel = computed(() => props.autoRefresh || '额度自动刷新未开启')
</script>

<template>
  <aside class="rail night">
    <button
      type="button"
      class="rail-link rail-home"
      aria-label="返回环形首页"
      @click="emit('home')"
    >
      <RailIcon name="ring" />
      <span class="rail-label" aria-hidden="true">返回环形首页</span>
    </button>
    <nav aria-label="主导航" class="rail-nav">
      <template v-for="(group, g) in groups" :key="g">
        <span v-if="g" class="rail-sep" aria-hidden="true" />
        <RouterLink
          v-for="item in group"
          :key="item.path"
          :to="item.path"
          class="rail-link"
          :class="{ active: isActive(item.path) }"
          :aria-current="isActive(item.path) ? 'page' : undefined"
        >
          <RailIcon :name="glyphs[item.path]!" :active="isActive(item.path)" />
          <span class="rail-label">{{ item.label }}</span>
        </RouterLink>
      </template>
    </nav>
    <div class="rail-foot">
      <span class="rail-link rail-status" :class="{ on: autoRefresh }" role="status" tabindex="0">
        <RailIcon v-if="autoRefresh" name="pulse" />
        <i v-else class="rail-status-off" aria-hidden="true" />
        <span class="rail-label">{{ refreshLabel }}</span>
      </span>
      <button type="button" class="rail-link" aria-label="应用设置" @click="emit('settings')">
        <RailIcon name="settings" />
        <span class="rail-label" aria-hidden="true">应用设置</span>
      </button>
    </div>
  </aside>
</template>

<style scoped>
.rail {
  --rail-key: 48px;
  --rail-gap: 6px;
  position: relative;
  z-index: 3;
  flex-shrink: 0;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: var(--rail-gap);
  width: 80px;
  padding: 14px 0 12px;
  background: var(--canvas);
  border-right: 1px solid var(--hairline);
}
.rail-nav {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: var(--rail-gap);
}
.rail-home {
  margin-bottom: 6px;
}
.rail-sep {
  width: 32px;
  height: 1px;
  margin: 6px 0;
  background: var(--hairline);
}
.rail-foot {
  margin-top: auto;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: var(--rail-gap);
}

.rail-link {
  position: relative;
  display: grid;
  place-items: center;
  flex-shrink: 0;
  width: var(--rail-key);
  height: var(--rail-key);
  min-height: 0;
  padding: 0;
  border: 0;
  border-radius: 14px;
  background: transparent;
  color: var(--muted);
  transition:
    background-color var(--motion-fast) var(--ease),
    color var(--motion-fast) var(--ease),
    transform var(--motion-fast) var(--ease);
}
.rail-link .rail-icon {
  width: 24px;
  height: 24px;
  opacity: 1;
}
/* 全局 nav a 规则给当前项画的左侧黄条，在图标侧栏里不需要。 */
.rail-link::before,
.rail-link::after {
  content: none;
}
.rail-link:hover {
  background: var(--elevated);
  color: var(--ink);
}
.rail-link:active {
  transform: scale(0.94);
}
.rail-link.active {
  background: var(--signal);
  color: var(--on-signal);
}
.rail-link:focus-visible {
  outline: 2px solid var(--focus);
  outline-offset: 2px;
}
.rail-home {
  color: var(--ink);
}

/* 悬停或聚焦时在右侧弹出名称；它同时是链接的可访问名称。 */
.rail-label {
  position: absolute;
  left: calc(100% + 14px);
  top: 50%;
  padding: 6px 10px;
  border: 1px solid var(--rule);
  border-radius: 6px;
  background: var(--elevated);
  color: var(--ink);
  font-size: 12px;
  line-height: 1.2;
  white-space: nowrap;
  pointer-events: none;
  opacity: 0;
  transform: translate(-4px, -50%);
  transition:
    opacity var(--motion-fast) var(--ease),
    transform var(--motion-fast) var(--ease);
}
.rail-link:is(:hover, :focus-visible) .rail-label {
  opacity: 1;
  transform: translate(0, -50%);
}

.rail-status {
  cursor: default;
}
.rail-status.on {
  color: var(--positive);
}
.rail-status-off {
  width: 8px;
  height: 8px;
  border-radius: 50%;
  border: 1.5px solid var(--faint);
}

@media (max-height: 860px) {
  .rail {
    --rail-key: 42px;
    --rail-gap: 3px;
    padding-top: 10px;
  }
  .rail-sep {
    margin: 3px 0;
  }
}
</style>
