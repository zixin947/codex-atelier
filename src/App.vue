<script setup lang="ts">
import { onMounted, onUnmounted, ref, computed, nextTick } from 'vue'
import { isTauri } from '@tauri-apps/api/core'
import { useAccountRefresh } from './app/accountRefresh'
import { useRoute, useRouter } from 'vue-router'
import { useAtelier } from './app/store'
import Icon from './shared/components/Icon.vue'
import Modal from './shared/components/Modal.vue'
import AppearanceSettings from './shared/components/AppearanceSettings.vue'
import HudNavigation from './shared/hud/HudNavigation.vue'
import AppRail from './shared/shell/AppRail.vue'
import { useNativeHud } from './shared/hud/native'
import EndfieldBackground from './shared/background/EndfieldBackground.vue'
import { nav } from './app/navigation'
import {
  startupAnimationActive,
  finishStartupInitialization,
  previewStartupAnimation,
} from './app/startup'
const workstation = ref<HTMLElement | null>(null)
const hudSurface = ref<HTMLElement | null>(null)
const hudExpanded = ref(false)
const route = useRoute()
const router = useRouter()
/* 环形首页保持原样（顶栏、HUD、状态栏）；其余页面使用夜航舱室外壳。 */
const hudOverview = computed(() => route.path === '/' && !hudExpanded.value)
const store = useAtelier(),
  settings = ref(false)
const accountRefresh = useAccountRefresh()
const refreshLabel = computed(() => {
  const ms = accountRefresh.status?.intervalMs
  if (!ms) return ''
  return ms < 60_000 ? `额度自动刷新 · 每 ${ms / 1000} 秒` : `额度自动刷新 · 每 ${ms / 60_000} 分钟`
})
function syncAccountRefresh() {
  void accountRefresh.sync()
}
function skip() {
  document.getElementById('main-content')?.focus()
}
function goHome() {
  hudExpanded.value = false
  void router.push('/')
}
const nativeHud = useNativeHud(
  hudSurface,
  () => hudOverview.value && !settings.value && !startupAnimationActive.value,
  () => nav.map((item) => item.label),
  (index) => {
    hudExpanded.value = true
    void router.push(nav[index]!.path)
  },
)
onMounted(() => {
  if (isTauri()) {
    void accountRefresh.initialize()
    window.addEventListener('focus', syncAccountRefresh)
  }
  finishStartupInitialization()
})
onUnmounted(() => window.removeEventListener('focus', syncAccountRefresh))
async function previewStartup() {
  settings.value = false
  await nextTick()
  previewStartupAnimation()
}
</script>
<template>
  <a class="skip-link" href="#main-content" @click.prevent="skip">跳转到主内容</a>
  <div
    ref="workstation"
    class="workstation"
    :class="{
      'hud-home': hudOverview,
      'hud-native-ready': nativeHud.ready.value,
      night: !hudOverview,
    }"
  >
    <EndfieldBackground
      v-if="hudOverview && workstation && !startupAnimationActive"
      :host="workstation"
    />
    <header v-if="hudOverview" class="topbar">
      <a class="brand" href="#/" aria-label="Codex Atelier 首页" @click="hudExpanded = false"
        ><span class="brand-mark"><i /><i /><i /></span
        ><span>CODEX <b>ATELIER</b><small>YOUR PERSONAL CONTROL ROOM</small></span></a
      >
      <div class="top-context mono tiny">ATELIER / ORBITAL HUD</div>
      <div class="top-actions">
        <span class="badge orange"><i class="dot" />环形概览</span>
        <button class="icon-button" aria-label="应用设置" @click="settings = true">
          <Icon name="settings" />
        </button>
      </div>
    </header>
    <div ref="hudSurface" class="shell-body">
      <p v-if="nativeHud.error.value" class="hud-native-error" role="alert">
        原生 HUD 加载失败：{{ nativeHud.error.value }}
      </p>
      <HudNavigation
        v-if="hudOverview"
        :items="nav"
        :expanded="false"
        @open="hudExpanded = true"
        @overview="hudExpanded = false"
      />
      <AppRail v-else :auto-refresh="refreshLabel" @home="goHome" @settings="settings = true" />
      <main
        v-show="!hudOverview"
        id="main-content"
        data-hud-panel
        tabindex="-1"
        :class="{ 'legacy-sheet day': !route.meta.night }"
      >
        <RouterView />
      </main>
    </div>
    <footer v-if="hudOverview && refreshLabel" class="statusbar">
      <span>额度自动刷新已开启</span>
    </footer>
  </div>
  <!-- 通知与设置弹窗挂在外壳之外，单独套一层 .night，在环形首页上也用夜航外观。 -->
  <div class="night shell-overlays">
    <div v-if="store.notice" class="toast" role="status">
      <Icon name="check" /><span>{{ store.notice }}</span
      ><button class="n-btn small icon quiet" aria-label="关闭通知" @click="store.notice = ''">
        <Icon name="close" />
      </button>
    </div>
    <Modal v-if="settings" title="工作站设置 / PREFERENCES" @close="settings = false"
      ><p class="n-label">APPEARANCE / PREFERENCES</p>
      <h2>外观与启动</h2>
      <AppearanceSettings @preview-startup="previewStartup" />
      <p class="muted">Codex Atelier · v0.1.0</p>
      <div class="modal-actions">
        <button class="n-btn primary" @click="settings = false">完成</button>
      </div></Modal
    >
  </div>
</template>

<style scoped>
.workstation.night {
  background: var(--canvas);
}
/* 未迁移的旧页面：放在浅色托盘里，保留原来的浅色令牌。迁移后的页面在路由里标
   meta.night，直接铺在深色画布上。 */
/* 已迁移页面铺 48px 的淡网格，对应设计稿 B 的画布。 */
.workstation.night main:not(.legacy-sheet) {
  background-image:
    linear-gradient(var(--grid-line) 1px, transparent 1px),
    linear-gradient(90deg, var(--grid-line) 1px, transparent 1px);
  background-size: 48px 48px;
}
.shell-overlays {
  display: contents;
}
main.legacy-sheet {
  margin: 10px 10px 10px 0;
  border-radius: 14px;
  background: var(--canvas);
  box-shadow: 0 0 0 1px #00000040;
}
</style>
