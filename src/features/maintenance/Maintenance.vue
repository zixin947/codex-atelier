<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import Icon from '../../shared/components/Icon.vue'
import Modal from '../../shared/components/Modal.vue'
import DiagnosticDialog from './DiagnosticDialog.vue'
import PageHeader from '../../shared/night/PageHeader.vue'
import { maintenanceService } from '../../services/maintenance'
import type {
  DiagnosticBundle,
  DiagnosticReport,
  MaintenanceAction,
  MaintenanceResult,
  MaintenanceSnapshot,
  MaintenanceUtilitySettings,
} from '../../types/maintenance'
import './maintenance.css'

/* 文案取自 AiMaMi 1.2.7 二进制常量区；仅把发送目标里的产品名换成 Atelier，因为接收地址由用户填写。
   排版：系统诊断是唯一的面板，其余功能按用途分组平铺成一张清单，不折叠、不再套卡片。 */

type Tool = MaintenanceAction | 'export' | 'send' | 'image'

interface Row {
  key: Tool
  title: string
  description: string
  action: string
  busy?: string
  confirm?: string
  confirmText?: string
  confirmAccept?: string
}

const diagnoseRow: Row = {
  key: 'diagnose',
  title: '系统诊断',
  description:
    '一站式排查并修复 Codex 运行问题：第三方污染、配置/认证/线程异常、旧库残留等，发现异常可一键修复并自动重启 Codex。',
  action: '运行诊断',
  busy: '诊断中...',
}

const imageRow: Row = {
  key: 'image',
  title: 'Image 声明过滤',
  description:
    '开启：在 ChatGPT 配置中关闭生图声明，并从中转请求中移除生图工具，避免不支持生图的上游返回 403；关闭：取消该限制并恢复声明透传，由模型和上游决定是否支持。此开关不会新增生图能力。',
  action: '切换',
}

const packageRows: Row[] = [
  {
    key: 'export',
    title: '调试日志',
    description:
      '导出脱敏诊断包，包含路由状态、线程一致性、系统诊断、进程占用和崩溃日志，方便定位异常原因。',
    action: '导出日志',
    busy: '导出中...',
  },
  {
    key: 'send',
    title: '发送诊断信息',
    description: '生成脱敏诊断包并安全发送至指定接收地址，用于定位特殊设备和兼容性问题。',
    action: '发送诊断',
    busy: '发送中...',
  },
]

const dataRows: Row[] = [
  {
    key: 'clean',
    title: '清理数据',
    description: '删除多余的认证备份、注册表备份和失效的快照条目，释放磁盘空间。',
    action: '开始清理',
    busy: '清理中...',
    confirm: '确定清理数据？',
    confirmText:
      '将移除缺少登录快照的账号索引，并删除 Atelier 的历史维护备份。删除的备份无法恢复；账号凭据和线程备份会保留。',
    confirmAccept: '开始清理',
  },
  {
    key: 'rebuild',
    title: '重建注册表',
    description: '扫描本地快照文件重新生成注册表，修复注册表损坏或数据不一致。',
    action: '开始重建',
    busy: '重建中...',
  },
]

const processRows: Row[] = [
  {
    key: 'forceKill',
    title: '关闭 Codex',
    description:
      '只请求 Codex 正常退出并等待。超时未退出即中止并报告仍存在的进程，不会结束任何进程，也不会自动重启客户端。',
    action: '关闭 Codex',
    busy: '关闭中...',
    confirm: '确定关闭 Codex？',
    confirmText:
      '将请求 Codex 正常退出并等待；超时未退出会中止并报告。不会强制结束进程，也不会自动重启。',
    confirmAccept: '关闭 Codex',
  },
  {
    key: 'restart',
    title: '重启 Codex',
    description: '按原版流程退出并重新启动本地 Codex 进程，应用配置变更或恢复异常状态。',
    action: '重启',
    busy: '运行中...',
    confirm: '确定重启 Codex？',
    confirmText: '将终止当前 Codex 进程并重新启动。正在进行的操作可能会中断。',
    confirmAccept: '重启',
  },
]

const sections = [
  { id: 'image', title: '生图', rows: [imageRow] },
  { id: 'package', title: '诊断包', rows: packageRows },
  { id: 'data', title: '本地数据', rows: dataRows },
  { id: 'process', title: 'Codex 进程', rows: processRows },
]

const snapshot = ref<MaintenanceSnapshot | null>(null)
const settings = ref<MaintenanceUtilitySettings | null>(null)
const loading = ref(true)
const busy = ref<Tool | null>(null)
const loadError = ref('')
const settingsError = ref('')
const errors = ref<Partial<Record<Tool, string>>>({})
const results = ref<Partial<Record<Tool, string>>>({})
const diagnosticOpen = ref(false)
const diagnosticReport = ref<DiagnosticReport | null>(null)
const confirmRow = ref<Row | null>(null)
const sendOpen = ref(false)
const endpoint = ref('')
const userNote = ref('')
const sendAccepted = ref(false)
const sendError = ref('')
let disposed = false

const locked = computed(() => loading.value || busy.value !== null || !snapshot.value)

const message = (e: unknown) => (e instanceof Error ? e.message : String(e))

async function load() {
  if (busy.value) return
  loading.value = true
  loadError.value = ''
  settingsError.value = ''
  const [a, b] = await Promise.allSettled([
    maintenanceService.snapshot(),
    maintenanceService.utilitySettings(),
  ])
  if (disposed) return
  if (a.status === 'fulfilled') snapshot.value = a.value
  else loadError.value = message(a.reason)
  if (b.status === 'fulfilled') {
    settings.value = b.value
    endpoint.value = b.value.diagnosticEndpoint ?? ''
  } else settingsError.value = message(b.reason)
  loading.value = false
}

/* 预览与写入在后端串成一步，用户不再逐步确认；清理会删掉找不回的备份，先在前端弹一次确认。 */
async function execute(action: MaintenanceAction): Promise<MaintenanceResult | null> {
  const plan = await maintenanceService.preview(action)
  return maintenanceService.apply(plan.ticket)
}

async function run(row: Row) {
  if (busy.value) return
  errors.value[row.key] = ''

  if (row.key === 'diagnose') {
    diagnosticOpen.value = true
    return
  }
  if (row.key === 'send') {
    sendOpen.value = true
    sendAccepted.value = false
    sendError.value = ''
    return
  }
  if (row.confirm) {
    confirmRow.value = row
    return
  }
  await perform(row.key)
}

async function perform(key: Tool) {
  busy.value = key
  try {
    if (key === 'export') {
      if (maintenanceService.saveBundle) {
        const saved = await maintenanceService.saveBundle()
        if (!disposed && saved.saved)
          results.value.export = `调试诊断包已导出：${saved.path ?? saved.summary}`
      } else {
        const bundle: DiagnosticBundle = await maintenanceService.exportBundle()
        if (disposed) return
        download(bundle)
      }
      return
    }
    if (key === 'image') {
      if (!settings.value) return
      const plan = await maintenanceService.previewImageCompat(!settings.value.imageCompat)
      const value = await maintenanceService.applyImageCompat(plan.ticket)
      if (disposed) return
      settings.value = value
      results.value.image = value.imageCompat
        ? '已更新，将在下一次中转请求立即生效'
        : '已更新，将在下一次中转请求立即生效'
      return
    }
    if (key === 'restart' || key === 'forceKill' || key === 'clean' || key === 'rebuild') {
      const value = await execute(key)
      if (disposed) return
      results.value[key] =
        key === 'restart'
          ? 'Codex 已重启'
          : key === 'forceKill'
            ? value?.summary || `已关闭 ${value?.changed ?? 0} 个进程`
            : (value?.summary ?? '已执行')
      try {
        snapshot.value = await maintenanceService.snapshot()
      } catch {
        /* 结果已写入，概览刷新失败不覆盖成功事实 */
      }
    }
  } catch (e) {
    if (!disposed) errors.value[key] = message(e)
  } finally {
    if (!disposed) busy.value = null
    confirmRow.value = null
  }
}

function download(bundle: DiagnosticBundle) {
  let url: string | undefined
  try {
    url = URL.createObjectURL(new Blob([new Uint8Array(bundle.bytes)], { type: 'application/zip' }))
    const a = document.createElement('a')
    a.href = url
    a.download = bundle.fileName
    a.click()
    results.value.export = `${bundle.summary} 已请求保存 ${bundle.fileName}。`
  } catch (e) {
    errors.value.export = `保存失败：${message(e)}`
  } finally {
    if (url) {
      const objectUrl = url
      setTimeout(() => URL.revokeObjectURL(objectUrl), 30000)
    }
  }
}

function diagnosticCompleted(value: DiagnosticReport) {
  diagnosticReport.value = value
  results.value.diagnose = `${value.items.length} 项检查 · ${issueCount.value} 项需处理`
}

const endpointValid = computed(() => {
  try {
    const url = new URL(endpoint.value)
    return (
      (url.protocol === 'https:' ||
        (url.protocol === 'http:' && ['localhost', '127.0.0.1', '[::1]'].includes(url.hostname))) &&
      !url.username &&
      !url.password &&
      !url.search &&
      !url.hash
    )
  } catch {
    return false
  }
})

async function send() {
  if (!endpointValid.value || !sendAccepted.value || busy.value) return
  busy.value = 'send'
  sendError.value = ''
  try {
    const value = await maintenanceService.sendBundle(endpoint.value.trim(), userNote.value.trim())
    if (disposed) return
    results.value.send = `${value.message}${value.reportId ? ` · ${value.reportId}` : ''}`
    sendOpen.value = false
    userNote.value = ''
  } catch (e) {
    if (!disposed) sendError.value = message(e)
  } finally {
    if (!disposed) busy.value = null
  }
}

const issueCount = computed(
  () =>
    diagnosticReport.value?.items.filter((i) => ['error', 'warning'].includes(i.status)).length ??
    0,
)
const imageOn = computed(() => !!settings.value?.imageCompat)

onMounted(load)
onBeforeUnmount(() => {
  disposed = true
})
</script>

<template>
  <section class="n-page maintenance mnt-page">
    <PageHeader
      sector="11"
      path="LOCAL / MAINTENANCE"
      title="维护工具"
      en="MAINTENANCE"
      description="先运行系统诊断；需要单独处理时，再用下面的工具。"
    >
      <span v-if="snapshot?.mode === 'demo'" class="n-tag caution mnt-demo"
        >演示数据 · 不连接本机</span
      >
    </PageHeader>

    <p v-if="loadError" class="n-note negative mnt-error" role="alert">
      <span>{{ loadError }}</span
      ><button type="button" class="n-link mnt-text-button" @click="load">重试</button>
    </p>

    <section class="n-panel mnt-hero" data-corner="tl" :data-row="diagnoseRow.key">
      <div class="mnt-hero-copy">
        <h2>{{ diagnoseRow.title }}</h2>
        <p>{{ diagnoseRow.description }}</p>
        <p
          v-if="results.diagnose"
          class="mnt-row-result"
          :data-issues="issueCount > 0 || undefined"
        >
          {{ results.diagnose }}
        </p>
        <p v-if="errors.diagnose" class="mnt-row-error" role="alert">{{ errors.diagnose }}</p>
      </div>
      <button
        type="button"
        class="n-btn primary mnt-action"
        :disabled="locked"
        :aria-busy="busy === 'diagnose'"
        @click="run(diagnoseRow)"
      >
        <Icon
          :name="busy === 'diagnose' ? 'refresh' : 'pulse'"
          :size="14"
          :class="{ spinning: busy === 'diagnose' }"
        />{{ busy === 'diagnose' ? (diagnoseRow.busy ?? '处理中...') : diagnoseRow.action }}
      </button>
    </section>

    <div class="mnt-sections">
      <section
        v-for="section in sections"
        :key="section.id"
        class="mnt-section"
        :data-section="section.id"
        :aria-labelledby="`mnt-section-${section.id}`"
      >
        <h2 :id="`mnt-section-${section.id}`">{{ section.title }}</h2>
        <div>
          <article v-for="row in section.rows" :key="row.key" :data-row="row.key" class="mnt-row">
            <h3>{{ row.title }}</h3>
            <div class="mnt-row-copy">
              <p>{{ row.description }}</p>
              <p v-if="results[row.key]" class="mnt-row-result">{{ results[row.key] }}</p>
              <p v-if="errors[row.key]" class="mnt-row-error" role="alert">
                {{ errors[row.key] }}
              </p>
              <p v-if="row.key === 'image' && settingsError" class="mnt-row-error" role="alert">
                {{ settingsError }}
              </p>
            </div>
            <button
              v-if="row.key === 'image'"
              type="button"
              class="n-switch mnt-switch"
              role="switch"
              :aria-checked="imageOn"
              :aria-label="row.title"
              :disabled="locked"
              @click="run(row)"
            >
              <small>{{ !settings ? '未读取' : imageOn ? '正在过滤' : '允许透传' }}</small
              ><span class="n-switch-track"><i /></span>
            </button>
            <button
              v-else
              type="button"
              class="n-btn mnt-action"
              :class="{ caution: row.key === 'forceKill' }"
              :disabled="locked"
              :aria-busy="busy === row.key"
              @click="run(row)"
            >
              <Icon v-if="busy === row.key" name="refresh" :size="13" class="spinning" />{{
                busy === row.key ? (row.busy ?? '处理中...') : row.action
              }}
            </button>
          </article>
        </div>
      </section>
    </div>

    <p class="n-statusbar mnt-foot">
      ATELIER / MAINTENANCE<template v-if="snapshot">
        · {{ snapshot.platform }} {{ snapshot.arch }} · {{ snapshot.version }}</template
      >
    </p>

    <Modal
      v-if="confirmRow"
      title="请确认"
      :close-disabled="busy === confirmRow.key"
      @close="confirmRow = null"
    >
      <div class="mnt-confirm">
        <h2>{{ confirmRow.confirm }}</h2>
        <p class="muted">{{ confirmRow.confirmText }}</p>
        <div class="modal-actions mnt-dialog-footer">
          <button type="button" class="n-btn mnt-text-button" @click="confirmRow = null">
            取消
          </button>
          <button
            type="button"
            class="n-btn primary mnt-primary-button"
            :disabled="!!busy"
            @click="perform(confirmRow.key)"
          >
            {{ confirmRow.confirmAccept }}
          </button>
        </div>
      </div>
    </Modal>

    <Modal
      v-if="sendOpen"
      title="发送诊断信息"
      :close-disabled="busy === 'send'"
      @close="sendOpen = false"
    >
      <div class="mnt-send">
        <p class="muted mnt-dialog-desc">可以补充问题现象、发生时间和操作步骤，便于快速定位。</p>
        <textarea
          v-model="userNote"
          class="n-input mnt-textarea"
          rows="4"
          aria-label="问题描述"
          placeholder="例如：开启路由后关闭失败，发生于刚才重启 ChatGPT 之后…"
        />
        <label class="n-form-field mnt-field">
          <span>接收地址</span>
          <input v-model="endpoint" class="n-input" type="url" placeholder="https://" />
        </label>
        <p class="muted mnt-hint">
          发送内容经过脱敏，不包含 Prompt、Token、API Key、Cookie 或完整对话。
        </p>
        <label class="n-check mnt-check">
          <input v-model="sendAccepted" type="checkbox" />
          <span>我确认向上述地址发送脱敏诊断包。</span>
        </label>
        <p v-if="sendError" class="n-note negative mnt-error" role="alert">
          <span>{{ sendError }}</span>
        </p>
        <div class="modal-actions mnt-dialog-footer">
          <button type="button" class="n-btn mnt-text-button" @click="sendOpen = false">
            取消
          </button>
          <button
            type="button"
            class="n-btn primary mnt-primary-button"
            :disabled="!endpointValid || !sendAccepted || !!busy"
            @click="send"
          >
            {{ busy === 'send' ? '发送中...' : '确认发送' }}
          </button>
        </div>
      </div>
    </Modal>

    <DiagnosticDialog
      v-if="diagnosticOpen"
      @close="diagnosticOpen = false"
      @completed="diagnosticCompleted"
    />
  </section>
</template>
