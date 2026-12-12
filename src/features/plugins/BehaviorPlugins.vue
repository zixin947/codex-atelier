<script setup lang="ts">
import { computed, ref, onMounted, onUnmounted } from 'vue'
import Modal from '../../shared/components/Modal.vue'
import Icon from '../../shared/components/Icon.vue'
import HookList from './HookList.vue'
import PluginModes from './PluginModes.vue'
import './plugins.css'
import PageHeader from '../../shared/night/PageHeader.vue'
import Readouts, { type Readout } from '../../shared/night/Readouts.vue'
import { useAtelier } from '../../app/store'
import { behaviorPluginService } from '../../services/plugins'
import type {
  BehaviorPlugin,
  BehaviorPluginService,
  PluginSnapshot,
  HookTrust,
} from '../../types/plugins'
import type { PluginModeService } from '../../types/pluginModes'
const props = defineProps<{ service?: BehaviorPluginService; modeService?: PluginModeService }>()
const adapter = props.service ?? behaviorPluginService
const store = useAtelier(),
  snapshot = ref<PluginSnapshot | null>(null),
  busy = ref(''),
  pendingAction = ref(''),
  error = ref(''),
  installing = ref<BehaviorPlugin | null>(null),
  receipts = ref<Record<string, { error: boolean; message: string }>>({})
function trustLabel(trust: HookTrust) {
  switch (trust.state) {
    case 'trusted':
      return '已信任'
    case 'reviewRequired':
      return trust.modified ? '定义已变化，需重新审阅' : '有 Hook 待信任'
    case 'notLoaded':
      return '未加载，无法判断信任'
    case 'notInstalled':
      return '尚未安装'
    case 'unavailable':
      return '无法读取'
  }
}
function stateLabel(plugin: BehaviorPlugin) {
  if (plugin.installed === null) return '状态未检测'
  if (!plugin.installed) return '尚未安装'
  return plugin.enabled ? '配置已启用' : '配置已停用'
}
function stateTone(plugin: BehaviorPlugin) {
  if (plugin.installed === false) return 'caution'
  return plugin.installed && plugin.enabled ? 'positive' : ''
}
/* 读不到就显示「—」，不把未检测算成 0。 */
const readouts = computed<Readout[]>(() => {
  const value = snapshot.value
  if (!value) return []
  const known = value.plugins.every((p) => p.installed !== null)
  const count = (pick: (p: BehaviorPlugin) => boolean) =>
    known ? `${value.plugins.filter(pick).length}/${value.plugins.length}` : '—'
  const total = value.plugins.reduce((sum, p) => sum + p.hookTrust.total, 0)
  const approved = value.plugins.reduce(
    (sum, p) => sum + p.hookTrust.trusted + p.hookTrust.managed,
    0,
  )
  const pending = value.plugins.reduce(
    (sum, p) => sum + p.hookTrust.untrusted + p.hookTrust.modified,
    0,
  )
  const bridge = value.desktopBridge
  return [
    { label: 'Installed · 已安装', value: count((p) => p.installed === true) },
    { label: 'Enabled · 已启用', value: count((p) => p.enabled === true), tone: 'positive' },
    {
      label: 'Hooks · 已批准',
      value: total ? `${approved}/${total}` : '—',
      hint: pending ? `${pending} 项待审阅` : undefined,
      tone: pending ? 'caution' : undefined,
    },
    {
      label: 'Desktop · 宿主',
      value: bridge.state === 'connected' ? `${bridge.loadedThreads} 会话` : '未连接',
      hint:
        bridge.state === 'connected' ? `${bridge.hosts} 个宿主 · 当前会话控制` : '开关在新对话生效',
    },
  ]
})
function hooksOff(plugin: BehaviorPlugin) {
  return plugin.installed === true && plugin.enabled === false
}
function modeBusy(id: string, value: boolean) {
  if (value) busy.value = `mode-${id}`
  else if (busy.value === `mode-${id}`) busy.value = ''
}
async function refresh(preserveReceipt = false) {
  if (busy.value) return
  busy.value = 'refresh'
  if (!preserveReceipt) {
    error.value = ''
    receipts.value = {}
  }
  try {
    snapshot.value = await adapter.status()
  } catch (e) {
    error.value = String(e)
  } finally {
    busy.value = ''
  }
}
async function mutate(plugin: BehaviorPlugin, operation: 'install' | 'toggle' | 'rollback') {
  if (!snapshot.value?.available || busy.value) return
  busy.value = plugin.id
  pendingAction.value =
    operation === 'toggle'
      ? plugin.enabled
        ? '正在停用并保存…'
        : '正在启用并保存…'
      : operation === 'rollback'
        ? '正在回退并读回…'
        : '正在安装…'
  error.value = ''
  const revision = snapshot.value.revision
  delete receipts.value[plugin.id]
  try {
    snapshot.value =
      operation === 'install'
        ? await adapter.install(plugin.id, revision)
        : operation === 'rollback'
          ? await adapter.rollback(plugin.id, revision)
          : await adapter.setEnabled(plugin.id, !plugin.enabled, revision)
    installing.value = null
    const updated = snapshot.value.plugins.find((p) => p.id === plugin.id)
    const message =
      operation === 'install'
        ? `${plugin.name} 已安装，默认停用 · Hook 状态见卡片`
        : `${plugin.name} ${updated?.enabled ? '已启用' : '已停用'} · 已保存并读回，${snapshot.value.runtimeReceipt ?? '请新建 Desktop 对话加载最新开关，无需重启应用'}`
    receipts.value[plugin.id] = { error: false, message }
    store.notify(message)
  } catch (e) {
    error.value = String(e)
    receipts.value[plugin.id] = { error: true, message: `操作未确认成功：${String(e)}` }
    try {
      snapshot.value = await adapter.status()
    } catch {
      /* Keep last known snapshot, with the error visible. */
    }
  } finally {
    busy.value = ''
    pendingAction.value = ''
  }
}
function resumeStatus() {
  if (!document.hidden && !installing.value && !busy.value) void refresh(true)
}
onMounted(() => {
  void refresh()
  window.addEventListener('focus', resumeStatus)
  document.addEventListener('visibilitychange', resumeStatus)
})
onUnmounted(() => {
  window.removeEventListener('focus', resumeStatus)
  document.removeEventListener('visibilitychange', resumeStatus)
})
</script>
<template>
  <section class="n-page plugins behavior-page">
    <PageHeader
      sector="08"
      path="WORKSPACE / BEHAVIOR PLUGINS"
      title="行为插件"
      en="PLUGINS"
      description="少一点折腾，多一点专注。Ponytail 与 Stop That Shit · Codex Desktop 插件管理"
    >
      <button type="button" class="n-btn plugin-refresh" :disabled="!!busy" @click="refresh()">
        <Icon name="refresh" :size="14" :class="{ spinning: busy === 'refresh' }" />{{
          busy === 'refresh' ? '检测中…' : '刷新本机状态'
        }}
      </button>
    </PageHeader>

    <div class="n-note plugin-scope">
      <div>
        <b>两个固定版本插件 · 用户级配置</b>
        <p>
          开关保存在本机，新的 Desktop 对话加载时生效。首次启用或定义变化时，需要按 Desktop
          提示审阅并信任该插件的 Hook。
        </p>
      </div>
      <span class="n-tag">USER SCOPE</span>
    </div>
    <p v-if="error" role="alert" class="n-note negative plugin-error">
      <span>{{ error }}</span>
    </p>
    <p
      v-if="snapshot && !snapshot.available"
      class="n-note caution plugin-unavailable"
      role="status"
    >
      <span>{{ snapshot.reason }}</span>
    </p>
    <div v-if="!snapshot" class="n-panel n-empty" role="status">正在读取 Desktop 内置引擎状态…</div>

    <template v-if="snapshot">
      <Readouts :items="readouts" />
      <div class="behavior-grid">
        <article
          v-for="plugin in snapshot.plugins"
          :key="plugin.id"
          class="n-panel plugin-card"
          :data-corner="plugin.enabled ? 'tl' : undefined"
          :data-plugin="plugin.id"
        >
          <header class="plugin-head">
            <span class="plugin-logo"
              ><Icon :name="plugin.id === 'ponytail' ? 'plug' : 'shield'" :size="22"
            /></span>
            <div class="plugin-name">
              <p class="n-label">
                {{ plugin.id === 'ponytail' ? 'SIMPLICITY' : 'TASK BOUNDARIES' }}
              </p>
              <h2>{{ plugin.name }}</h2>
            </div>
            <span class="n-tag" :class="stateTone(plugin)">{{ stateLabel(plugin) }}</span>
          </header>

          <div class="plugin-body">
            <h3 class="plugin-summary">{{ plugin.summary }}</h3>
            <p class="behavior-description">{{ plugin.description }}</p>

            <div class="plugin-load">
              <span class="plugin-load-copy"
                ><b>插件加载开关</b
                ><small
                  :title="
                    snapshot.desktopBridge.state === 'connected'
                      ? '影响该宿主的全部已加载会话；共用宿主的其他客户端也可能受到影响。'
                      : undefined
                  "
                  >{{
                    busy === plugin.id
                      ? pendingAction
                      : plugin.installed
                        ? snapshot.desktopBridge.state === 'connected'
                          ? '当前会话控制 · ' +
                            snapshot.desktopBridge.loadedThreads +
                            ' 个已加载会话'
                          : '新对话生效 · 无需重启 Desktop'
                        : '先安装，再启用'
                  }}</small
                ></span
              ><button
                type="button"
                class="n-switch"
                role="switch"
                :aria-checked="plugin.enabled === true"
                :aria-label="`${plugin.name} 插件加载`"
                :disabled="!snapshot.available || !plugin.installed || !!busy || plugin.duplicates"
                @click="mutate(plugin, 'toggle')"
              >
                <span class="n-switch-track"><i /></span>
              </button>
            </div>
            <div
              v-if="receipts[plugin.id]"
              class="n-note plugin-operation-result"
              :class="receipts[plugin.id]!.error ? 'negative failed' : 'positive'"
              :role="receipts[plugin.id]!.error ? 'alert' : 'status'"
            >
              <span>{{ receipts[plugin.id]!.message }}</span>
              <button
                v-if="receipts[plugin.id]!.error"
                type="button"
                class="n-link"
                :disabled="!!busy"
                @click="refresh()"
              >
                刷新状态
              </button>
            </div>
            <div class="behavior-actions">
              <button
                v-if="!plugin.installed"
                type="button"
                class="n-btn primary"
                :disabled="!snapshot.available || !!busy"
                @click="installing = plugin"
              >
                <Icon name="box" :size="14" />安装固定版本</button
              ><button
                v-else
                type="button"
                class="n-btn"
                :disabled="!snapshot.available || !plugin.canRollback || !!busy"
                @click="mutate(plugin, 'rollback')"
              >
                <Icon name="history" :size="14" />回退上次切换</button
              ><span class="n-label">{{ plugin.license }} / OFFICIAL SOURCE</span>
            </div>

            <PluginModes
              :plugin-id="plugin.id"
              :installed="plugin.installed"
              :enabled="plugin.enabled"
              :duplicates="plugin.duplicates"
              :locked="!!busy && busy !== `mode-${plugin.id}`"
              :service="modeService"
              @busy="modeBusy(plugin.id, $event)"
            />

            <div
              class="behavior-trust"
              :class="{
                'trust-ok': plugin.enabled === true && plugin.hookTrust.state === 'trusted',
                'trust-review':
                  plugin.enabled === true && plugin.hookTrust.state === 'reviewRequired',
              }"
              role="status"
              :aria-label="`${plugin.name} Hook 信任状态`"
            >
              <Icon
                :name="
                  hooksOff(plugin)
                    ? 'plug'
                    : plugin.hookTrust.state === 'trusted'
                      ? 'shield'
                      : plugin.hookTrust.state === 'reviewRequired'
                        ? 'alert'
                        : 'terminal'
                "
                :size="16"
              />
              <div>
                <b>{{
                  hooksOff(plugin)
                    ? 'Hooks · 随插件停用'
                    : plugin.enabled === true
                      ? 'Hooks · 随插件加载'
                      : 'Hooks · 状态未检测'
                }}</b>
                <p v-if="hooksOff(plugin)">
                  总开关已关闭，新会话不加载该插件的 Hook；已建立的信任记录会保留。
                </p>
                <template v-else>
                  <p>信任状态 · {{ trustLabel(plugin.hookTrust) }}</p>
                  <p v-if="plugin.hookTrust.total">
                    {{ plugin.hookTrust.trusted + plugin.hookTrust.managed }}/{{
                      plugin.hookTrust.total
                    }}
                    已批准
                    <span v-if="plugin.hookTrust.untrusted">
                      · {{ plugin.hookTrust.untrusted }} 项待信任</span
                    >
                    <span v-if="plugin.hookTrust.modified">
                      · {{ plugin.hookTrust.modified }} 项定义变化</span
                    >
                  </p>
                  <p v-if="plugin.hookTrust.state === 'reviewRequired'">
                    请新建 Desktop 对话，按宿主提示审阅当前定义并决定是否信任。
                  </p>
                </template>
              </div>
            </div>
            <HookList
              :plugin-name="plugin.name"
              :plugin-id="plugin.pluginId"
              :plugin-enabled="plugin.enabled"
              :hooks="plugin.hookTrust.hooks"
            />
            <dl class="n-facts behavior-meta">
              <dt>固定版本</dt>
              <dd class="n-num">{{ plugin.tag }}</dd>
              <dt>已安装版本</dt>
              <dd class="n-num">{{ plugin.installedVersion ?? '—' }}</dd>
              <dt>开源许可证</dt>
              <dd>{{ plugin.license }}</dd>
              <dt>来源</dt>
              <dd>
                <a
                  class="n-link"
                  :href="`https://github.com/${plugin.repository}/tree/${plugin.tag}`"
                  target="_blank"
                  rel="noopener noreferrer"
                  >{{ plugin.repository }} ↗</a
                >
              </dd>
            </dl>
            <p v-if="plugin.duplicates" role="alert" class="n-note negative plugin-duplicate">
              <span>发现同名插件来自两个市场。请在 Codex 中保留一个来源，再刷新。</span>
            </p>
          </div>
        </article>
      </div>
      <p class="n-statusbar">
        <span
          ><i />{{ snapshot.available ? 'LOCAL' : 'PREVIEW' }} · {{ snapshot.configTarget }}</span
        ><span>Desktop {{ snapshot.hostVersion ?? '版本未读取' }}</span
        ><span>{{ snapshot.desktopBridge.message }}</span>
      </p>
    </template>

    <Modal
      v-if="installing"
      :title="`安装 ${installing.name}`"
      @close="!busy && (installing = null)"
      ><p class="n-label">INSTALL / {{ installing.tag }}</p>
      <h2>把它加入你的工作间。</h2>
      <p class="muted">
        将从官方 GitHub 仓库下载固定版本，并通过 Desktop 内置引擎安装到用户级插件中。需要网络、Git
        与受支持的 Codex Desktop，不要求另外安装 CLI。
      </p>
      <div class="install-preview">
        <b>{{ installing.repository }}</b
        ><code>{{ installing.tag }} → {{ installing.id }}@atelier-companions</code>
        <p>安装完成后默认停用。启用加载后，请在新的 Codex 会话中按宿主提示审阅 Hook。</p>
      </div>
      <p v-if="error" role="alert" class="n-note negative">
        <span>{{ error }}</span>
      </p>
      <div class="modal-actions">
        <button type="button" class="n-btn" :disabled="!!busy" @click="installing = null">
          取消</button
        ><button
          type="button"
          class="n-btn primary"
          :disabled="!!busy"
          @click="mutate(installing, 'install')"
        >
          {{ busy ? '下载与安装中…' : '安装并保持停用' }}
        </button>
      </div></Modal
    >
  </section>
</template>
