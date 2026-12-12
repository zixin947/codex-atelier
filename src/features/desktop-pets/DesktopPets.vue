<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { listen } from '@tauri-apps/api/event'
import { invoke, isTauri } from '@tauri-apps/api/core'
import Icon from '../../shared/components/Icon.vue'
import PageHeader from '../../shared/night/PageHeader.vue'
const native = isTauri()
const state = ref<{ version: string; installed: boolean; running: boolean } | null>(null)
const busy = ref('')
const error = ref('')
const notice = ref('')
const installOpen = ref(false)
const progress = ref('')
async function refresh() {
  state.value = await invoke('desktop_pet_action', { action: 'status' })
}
async function run(action: string) {
  busy.value = action
  error.value = ''
  notice.value = ''
  let unlisten: (() => void) | undefined
  try {
    if (action === 'install') {
      progress.value = '正在准备安装…'
      unlisten = await listen<string>('desktop-pet-install-progress', (event) => {
        progress.value = event.payload
      })
    }
    if (action === 'status' || action === 'refresh-quota') {
      state.value = await invoke('desktop_pet_action', { action })
    } else {
      await invoke('desktop_pet_action', { action })
      installOpen.value = false
      await refresh()
      notice.value =
        action === 'install'
          ? '桌宠组件已安装。'
          : action === 'stop'
            ? '已请求停止桌宠。'
            : '已打开桌宠，可从托盘或人物菜单进入设置。'
    }
  } catch (e) {
    error.value = String(e)
  } finally {
    unlisten?.()
    busy.value = ''
  }
}
const stateLabel = computed(() =>
  !native
    ? '请在桌面应用中管理'
    : !state.value
      ? '正在读取状态'
      : state.value.running
        ? '运行中'
        : state.value.installed
          ? '已停止'
          : '未安装',
)
onMounted(() => {
  if (native) void run('status')
})
</script>
<template>
  <section class="n-page desktop-pets">
    <PageHeader
      sector="10"
      path="WORKSPACE / DESKTOP PETS"
      title="桌宠"
      en="DESKTOP PETS"
      description="陪在桌面或跟随 Codex 窗口的小助手，安装与启停都在这里。"
    />
    <section
      class="n-panel pet-card"
      :data-corner="state?.running ? 'tl' : undefined"
      aria-label="GPT小龙娘控制"
    >
      <div class="pet-portrait">
        <img src="/desktop-pets/gpt-dragon.png" alt="GPT小龙娘" />
      </div>
      <div class="pet-controls">
        <div class="pet-heading">
          <div>
            <p class="n-label">COMPANION · GPT-DRAGON-GIRL</p>
            <h2>
              GPT小龙娘<small class="n-num">v{{ state?.version || '0.3.0' }}</small>
            </h2>
          </div>
          <button
            type="button"
            class="n-btn small icon"
            aria-label="刷新状态与额度"
            title="刷新状态与额度"
            :disabled="!native || !!busy"
            @click="run('refresh-quota')"
          >
            <Icon name="refresh" :size="14" :class="{ spinning: busy === 'refresh-quota' }" />
          </button>
        </div>
        <span class="n-tag pet-state" :class="{ positive: state?.running }"
          ><i v-if="state?.running" />{{ stateLabel }}</span
        >
        <div class="pet-actions">
          <button
            type="button"
            class="n-btn primary"
            :disabled="!native || !!busy || !state?.installed"
            @click="run('desktop')"
          >
            独立桌面
          </button>
          <button
            type="button"
            class="n-btn"
            :disabled="!native || !!busy || !state?.installed"
            @click="run('follow')"
          >
            跟随 Codex
          </button>
          <button
            type="button"
            class="n-btn"
            :disabled="!native || !!busy || !state?.installed"
            @click="run('open')"
          >
            显示桌宠
          </button>
          <button
            type="button"
            class="n-btn"
            :disabled="!native || !!busy || !state?.running"
            @click="run('stop')"
          >
            停止
          </button>
        </div>
        <button
          type="button"
          class="n-link pet-install-toggle"
          :disabled="!native || !!busy"
          :aria-expanded="installOpen"
          @click="installOpen = !installOpen"
        >
          {{ state?.installed ? '重新安装' : '安装桌宠' }}
        </button>
      </div>
      <div v-if="installOpen" class="pet-install">
        <p>将下载组件并启用后台服务，与小鲸鱼共用数据。</p>
        <div class="pet-actions">
          <button type="button" class="n-btn primary" :disabled="!!busy" @click="run('install')">
            确认安装
          </button>
          <button type="button" class="n-btn" :disabled="!!busy" @click="installOpen = false">
            取消
          </button>
        </div>
      </div>
      <p v-if="error" class="n-note negative pet-message" role="alert">
        <span>{{ error }}</span>
      </p>
      <p v-else-if="busy" class="n-note pet-message" role="status">
        <span>{{ busy === 'install' ? progress : '正在处理…' }}</span>
      </p>
      <p v-else-if="notice" class="n-note positive pet-message" role="status">
        <span>{{ notice }}</span>
      </p>
    </section>
    <p class="n-statusbar">
      <span><i />{{ native ? 'LOCAL' : 'PREVIEW' }} · GPT-Dragon-Girl</span
      ><span>代码 MIT · 美术素材另计</span><span>组件随应用打包</span>
    </p>
  </section>
</template>
<style scoped>
.pet-card {
  display: grid;
  grid-template-columns: 168px minmax(0, 1fr);
  align-items: center;
  gap: 24px;
  max-width: 860px;
  padding: 22px;
}
.pet-portrait {
  display: grid;
  place-items: center;
  height: 196px;
  border: 1px solid var(--hairline);
  background:
    linear-gradient(var(--hairline) 1px, transparent 1px) 0 0 / 24px 24px,
    linear-gradient(90deg, var(--hairline) 1px, transparent 1px) 0 0 / 24px 24px,
    var(--inset);
}
.pet-portrait img {
  width: 100%;
  height: 180px;
  object-fit: contain;
}
.pet-heading {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 12px;
  margin-bottom: 12px;
}
.pet-heading h2 {
  display: flex;
  align-items: baseline;
  gap: 10px;
  margin: 4px 0 0;
  font-size: 22px;
  font-weight: 600;
}
.pet-heading small {
  color: var(--muted);
  font-size: 12px;
  font-weight: 400;
}
.pet-state i {
  width: 6px;
  height: 6px;
  border-radius: 50%;
  background: currentColor;
}
.pet-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  margin: 18px 0 12px;
}
.pet-install-toggle {
  font-size: 12px;
}
.pet-install,
.pet-message {
  grid-column: 1 / -1;
}
.pet-install {
  padding-top: 16px;
  border-top: 1px solid var(--hairline);
  font-size: 13px;
}
.pet-install p {
  margin: 0;
  color: var(--muted);
}
.pet-install .pet-actions {
  margin-bottom: 0;
}
@media (max-width: 1100px) {
  .pet-card {
    grid-template-columns: 120px minmax(0, 1fr);
    gap: 18px;
  }
  .pet-portrait {
    height: 160px;
  }
  .pet-portrait img {
    height: 144px;
  }
}
</style>
