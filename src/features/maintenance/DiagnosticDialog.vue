<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref } from 'vue'
import Modal from '../../shared/components/Modal.vue'
import Icon from '../../shared/components/Icon.vue'
import CircuitBoard from './CircuitBoard.vue'
import MechCounter from './MechCounter.vue'
import { lockedPieces } from './circuit'
import diagnosticMeme from '../../assets/maintenance/diagnostic-ciallo.png'
import { maintenanceService } from '../../services/maintenance'
import type {
  DiagnosticFixResult,
  DiagnosticGroup,
  DiagnosticItem,
  DiagnosticReport,
  RepairStage,
} from '../../types/maintenance'
import {
  CELLS,
  cellsOf,
  needsQuietWindow,
  progressOf,
  stepsFor,
  type RepairStep,
  type StepSpec,
} from './repairProgress'

/* 结构与文案对齐 AiMaMi 1.2.7 系统诊断：弹窗标题、四组滚动列表、条目行、
   修复按钮、修复结果块。交互按原版执行一键修复，不再由用户逐步确认；
   备份与读回校验仍在后端完成。 */

const emit = defineEmits<{ close: []; completed: [report: DiagnosticReport] }>()

const report = ref<DiagnosticReport | null>(null)
const log = ref<string[]>([])
const error = ref('')
const busy = ref<'scan' | 'fix' | 'all' | null>(null)
const fixingId = ref<string | null>(null)
const expanded = ref(new Set<string>())
const content = ref<HTMLElement>()
let scrolled = false
let generation = 0
let alive = true

/* 修复进度：阶段由后端事件推进，见 repairProgress.ts。 */
interface Progress {
  target: string
  steps: StepSpec[]
  stage: RepairStep
  stageAt: number
  startedAt: number
  endedAt: number | null
  outcome: 'running' | 'done' | 'failed'
  /** 后端结果里未修复的项数；为 0 且 outcome 为 failed 表示调用本身出错。 */
  unfixed: number
}
const progress = ref<Progress | null>(null)
const percent = ref(0)
const now = ref(Date.now())
const justFixed = ref(new Set<string>())
/* 检测：没有分段事件，只做不定进度的扫描动画和计时，不虚构百分比；
   结果到达后各行按顺序浮现一次。 */
const scanStartedAt = ref(0)
const revealing = ref(false)
let revealTimer: ReturnType<typeof setTimeout> | undefined
let ticker: ReturnType<typeof setInterval> | undefined
let unlisten: (() => void) | undefined

const groups: { id: DiagnosticGroup; name: string }[] = [
  { id: 'config', name: '配置' },
  { id: 'auth', name: '认证' },
  { id: 'runtime', name: '运行时与线程' },
  { id: 'env', name: '环境与磁盘' },
]

const message = (e: unknown) => (e instanceof Error ? e.message : String(e))

/* 过渡态：原版把每一行 label 换成「过渡说明 + 原始检测：<label>」 */
const transitionPrefix =
  '智能路由正在切换（线程收敛进行中，线程越多/磁盘越慢耗时越长）。' +
  '该项是过渡态，收敛完成后会自动消失——请勿在切换过程中点击修复或反复开关。原始检测：'

function labelOf(item: DiagnosticItem) {
  return report.value?.transitionInFlight ? transitionPrefix + item.label : item.label
}

function itemsOf(group: DiagnosticGroup) {
  return (report.value?.items ?? []).filter((i) => i.group === group)
}

const fixableCount = computed(() => {
  const value = report.value
  if (!value || value.transitionInFlight) return 0
  return value.items.filter((i) => i.fixable && i.status !== 'ok').length
})

const allClear = computed(
  () =>
    !busy.value &&
    report.value !== null &&
    report.value.items.length > 0 &&
    report.value.items.every((item) => item.status === 'ok') &&
    !report.value.transitionInFlight &&
    !error.value,
)

function isFixable(item: DiagnosticItem) {
  return item.fixable && item.status !== 'ok' && !report.value?.transitionInFlight
}

function stepState(index: number) {
  const value = progress.value
  if (!value) return 'pending'
  if (value.outcome === 'done') return 'done'
  const current = value.steps.findIndex((s) => s.id === value.stage)
  if (index < current) return 'done'
  if (index > current) return 'pending'
  return value.outcome === 'failed' ? 'failed' : 'active'
}

function stepStatus(index: number) {
  const state = stepState(index)
  if (state === 'failed') return progress.value?.unfixed ? '未通过' : '中止'
  return state === 'done' ? '完成' : state === 'active' ? '作业中' : '待机'
}

function cellOn(index: number, cell: number) {
  const value = progress.value
  if (!value) return false
  const state = stepState(index)
  if (state === 'done') return true
  if (state === 'pending') return false
  return cell <= cellsOf(value.steps[index], percent.value)
}

/* 电路板上锁定的元件数只由已确认的步骤决定。 */
const locked = computed(() => {
  const value = progress.value
  if (!value) return 0
  const total = value.steps.length
  const done = value.steps.filter((_, index) => stepState(index) === 'done').length
  return lockedPieces(done, total)
})

const progressTag = computed(() => {
  const outcome = progress.value?.outcome
  return outcome === 'done' ? 'COMPLETE' : outcome === 'failed' ? 'HALT' : 'REPAIR'
})

const progressHeadline = computed(() => {
  const value = progress.value
  if (!value) return ''
  if (value.outcome === 'done') return '修复完成'
  if (value.outcome === 'failed') return '修复未完成'
  return value.target === 'all' ? '正在全部修复' : '正在修复'
})

const progressHint = computed(() => {
  const value = progress.value
  if (!value) return ''
  if (value.outcome === 'done') return '已完成复检，结果见下方'
  if (value.outcome === 'failed') {
    return value.unfixed
      ? `${value.unfixed} 项未修复成功，详情见下方修复结果`
      : '已停止，原因见上方提示'
  }
  return value.steps.find((s) => s.id === value.stage)?.hint ?? ''
})

const elapsed = computed(() => {
  const value = progress.value
  if (!value) return ''
  return `${(((value.endedAt ?? now.value) - value.startedAt) / 1000).toFixed(1)} 秒`
})

const scanElapsed = computed(() =>
  ((now.value - scanStartedAt.value) / 1000).toFixed(1).padStart(4, '0'),
)

const order = computed(() => new Map((report.value?.items ?? []).map((i, index) => [i.id, index])))

function revealDelay(id: string | undefined) {
  return { '--i': Math.min(order.value.get(id ?? '') ?? 0, 16) }
}

function isRepairing(item: DiagnosticItem) {
  const value = progress.value
  return (
    value?.outcome === 'running' &&
    isFixable(item) &&
    (value.target === 'all' || value.target === item.id)
  )
}

function startTicker() {
  if (!ticker) ticker = setInterval(tick, 100)
}

function tick() {
  now.value = Date.now()
  const value = progress.value
  if (value?.outcome !== 'running') return
  const next = progressOf(value.steps, value.stage, (now.value - value.stageAt) / 1000)
  percent.value = Math.max(percent.value, next)
}

function startProgress(target: string, itemIds: string[]) {
  stopTicker()
  const at = Date.now()
  progress.value = {
    target,
    steps: stepsFor(needsQuietWindow(itemIds)),
    stage: 'plan',
    stageAt: at,
    startedAt: at,
    endedAt: null,
    outcome: 'running',
    unfixed: 0,
  }
  percent.value = 0
  justFixed.value = new Set()
  startTicker()
}

function advanceProgress(stage: RepairStage) {
  const value = progress.value
  if (value?.outcome !== 'running') return
  if (!value.steps.some((s) => s.id === stage)) value.steps = stepsFor(true)
  const current = value.steps.findIndex((s) => s.id === value.stage)
  if (value.steps.findIndex((s) => s.id === stage) <= current) return
  value.stage = stage
  value.stageAt = Date.now()
  tick()
}

/* 结果为 null 表示调用出错；后端返回了失败项时同样停在失败态，不显示完成。 */
function finishProgress(result: DiagnosticFixResult | null) {
  const value = progress.value
  if (value?.outcome !== 'running') return
  stopTicker()
  now.value = Date.now()
  value.endedAt = now.value
  justFixed.value = new Set(result?.fixedIds ?? [])
  if (!result || result.failedIds.length) {
    value.outcome = 'failed'
    value.unfixed = result?.failedIds.length ?? 0
    return
  }
  value.outcome = 'done'
  percent.value = 100
  setTimeout(() => {
    if (progress.value === value) progress.value = null
    justFixed.value = new Set()
  }, 3400)
}

function stopTicker() {
  if (ticker) clearInterval(ticker)
  ticker = undefined
}

function toggle(id: string) {
  const next = new Set(expanded.value)
  next.has(id) ? next.delete(id) : next.add(id)
  expanded.value = next
}

async function scan() {
  if (busy.value) return
  const token = ++generation
  busy.value = 'scan'
  error.value = ''
  log.value = []
  progress.value = null
  justFixed.value = new Set()
  scanStartedAt.value = now.value = Date.now()
  startTicker()
  try {
    const value = await maintenanceService.runDiagnostics()
    if (!alive || token !== generation) return
    report.value = value
    emit('completed', value)
    revealing.value = true
    clearTimeout(revealTimer)
    revealTimer = setTimeout(() => (revealing.value = false), 1200)
    if (!scrolled) {
      scrolled = true
      await nextTick()
      content.value?.querySelector<HTMLElement>('.mnt-groups')?.scrollTo({ top: 0 })
    }
  } catch (e) {
    if (alive && token === generation) {
      error.value = message(e)
    }
  } finally {
    if (alive && token === generation) {
      busy.value = null
      stopTicker()
    }
  }
}

/* 原版「修复」是一键执行：这里把预览与写入串成一次调用，中途失败即终止。 */
async function fix(itemId: string) {
  if (busy.value || !alive) return
  const token = ++generation
  busy.value = 'fix'
  fixingId.value = itemId
  error.value = ''
  startProgress(itemId, [itemId])
  try {
    const applied =
      itemId === 'codex_home_writable'
        ? await maintenanceService
            .previewDirectoryProbe()
            .then((plan) => maintenanceService.applyDirectoryProbe(plan.ticket))
        : await maintenanceService
            .previewRepair(itemId)
            .then((plan) => maintenanceService.applyRepair(plan.ticket))
    if (!alive || token !== generation) return
    showLog(applied)
    advanceProgress('report')
    await refresh(token)
    finishProgress(applied)
  } catch (e) {
    if (alive && token === generation) {
      error.value = message(e)
      finishProgress(null)
    }
  } finally {
    if (alive && token === generation) {
      busy.value = null
      fixingId.value = null
    }
  }
}

async function fixAll() {
  if (busy.value || !alive || !fixableCount.value) return
  const token = ++generation
  busy.value = 'all'
  error.value = ''
  startProgress(
    'all',
    (report.value?.items ?? []).filter(isFixable).map((i) => i.id),
  )
  try {
    const plan = await maintenanceService.previewRepair('all')
    if (!alive || token !== generation) return
    const applied = await maintenanceService.applyRepair(plan.ticket)
    if (!alive || token !== generation) return
    if (report.value && applied.report.checkedAt < report.value.checkedAt) {
      progress.value = null
      return
    }
    showLog(applied)
    report.value = applied.report
    emit('completed', applied.report)
    finishProgress(applied)
  } catch (e) {
    if (alive && token === generation) {
      error.value = message(e)
      finishProgress(null)
    }
  } finally {
    if (alive && token === generation) busy.value = null
  }
}

function showLog(result: DiagnosticFixResult) {
  log.value = result.details
}

async function refresh(token: number) {
  const value = await maintenanceService.runDiagnostics()
  if (!alive || token !== generation) return
  report.value = value
  emit('completed', value)
}

function close() {
  if (busy.value !== 'all' && busy.value !== 'fix') emit('close')
}

onMounted(() => {
  void maintenanceService.onRepairStage(advanceProgress).then((stop) => {
    if (alive) unlisten = stop
    else stop()
  })
  void scan()
})
onBeforeUnmount(() => {
  alive = false
  generation++
  stopTicker()
  clearTimeout(revealTimer)
  unlisten?.()
})
</script>

<template>
  <Modal
    class="mnt-dialog-modal"
    title="系统诊断"
    :close-disabled="busy === 'fix' || busy === 'all'"
    @close="close"
  >
    <div ref="content" class="mnt-dialog" :aria-busy="!!busy">
      <p v-if="!allClear" class="muted mnt-dialog-desc">
        全面检测 Codex
        运行环境：配置文件、认证状态、进程健康、线程数据和磁盘权限，发现异常可一键修复。
      </p>

      <p v-if="error && !allClear" class="n-note negative mnt-error" role="alert">
        <span>{{ error }}</span>
      </p>

      <section v-if="progress" class="mnt-rig mnt-progress" :data-outcome="progress.outcome">
        <CircuitBoard
          :key="progress.startedAt"
          mode="repair"
          :locked="locked"
          :outcome="progress.outcome"
        />
        <div class="mnt-rig-side">
          <span class="mnt-rig-tag" aria-hidden="true">{{ progressTag }}</span>
          <div role="status">
            <p class="mnt-rig-title">{{ progressHeadline }}</p>
            <p :key="progressHint" class="mnt-rig-hint">{{ progressHint }}</p>
          </div>
          <div
            class="mnt-figure"
            role="progressbar"
            aria-label="修复进度"
            aria-valuemin="0"
            aria-valuemax="100"
            :aria-valuenow="Math.floor(percent)"
          >
            <MechCounter class="mnt-figure-value" :value="percent" :digits="3" />
            <span class="mnt-figure-side"
              ><b>%</b><span class="mnt-progress-time">{{ elapsed }}</span></span
            >
          </div>
        </div>
        <ol class="mnt-progress-steps" :style="{ '--steps': progress.steps.length }">
          <li
            v-for="(step, index) in progress.steps"
            :key="step.id"
            class="mnt-step"
            :data-state="stepState(index)"
          >
            <span class="mnt-step-cells" aria-hidden="true">
              <i
                v-for="cell in CELLS"
                :key="cell"
                :data-on="cellOn(index, cell) || undefined"
                :style="{ '--c': cell - 1 }"
              />
            </span>
            <span class="mnt-step-label">{{ step.label }}</span>
            <span class="mnt-step-status">{{ stepStatus(index) }}</span>
          </li>
        </ol>
      </section>

      <section v-if="busy === 'scan'" class="mnt-rig mnt-scan">
        <CircuitBoard mode="scan" />
        <div class="mnt-rig-side">
          <span class="mnt-rig-tag" aria-hidden="true">INSPECT</span>
          <div role="status">
            <p class="mnt-rig-title">正在检测…</p>
            <p class="mnt-rig-hint">逐项读取配置、认证、进程、线程库与磁盘权限</p>
          </div>
          <div class="mnt-figure" aria-hidden="true">
            <span class="mnt-figure-value">{{ scanElapsed }}</span>
            <span class="mnt-figure-side"><b>秒</b></span>
          </div>
        </div>
        <ul class="mnt-scan-lanes">
          <li v-for="(group, index) in groups" :key="group.id" :style="{ '--n': index }">
            <span class="mnt-scan-lane" aria-hidden="true" />
            <span class="mnt-scan-lane-name">{{ group.name }}</span>
          </li>
        </ul>
      </section>

      <div v-else-if="allClear" class="mnt-clear" role="status">
        <div class="mnt-clear-copy">
          <span class="mnt-clear-check"><Icon name="check" :size="18" /></span>
          <p>当前诊断一切正常</p>
        </div>
        <img
          class="mnt-clear-meme"
          :src="diagnosticMeme"
          alt="Ciallo，开心比耶的表情包"
          width="128"
          height="96"
        />
      </div>

      <template v-else-if="report">
        <div class="mnt-groups" :data-reveal="revealing || undefined">
          <section v-for="group in groups" :key="group.id" class="mnt-group">
            <template v-if="itemsOf(group.id).length">
              <p class="n-label mnt-group-label" :style="revealDelay(itemsOf(group.id)[0]?.id)">
                {{ group.name }}
              </p>
              <div
                v-for="item in itemsOf(group.id)"
                :key="item.id"
                class="mnt-item"
                :data-status="item.status"
                :data-repairing="isRepairing(item) || undefined"
                :data-fixed="justFixed.has(item.id) || undefined"
                :style="revealDelay(item.id)"
              >
                <div class="mnt-item-row">
                  <Icon
                    :name="
                      item.status === 'ok'
                        ? 'check'
                        : item.status === 'error'
                          ? 'close'
                          : item.status === 'warning'
                            ? 'alert'
                            : 'list'
                    "
                    :size="14"
                    class="mnt-item-icon"
                  />
                  <button
                    type="button"
                    class="mnt-item-label"
                    :aria-expanded="expanded.has(item.id)"
                    @click="item.detail && toggle(item.id)"
                  >
                    {{ labelOf(item) }}
                  </button>
                  <button
                    v-if="isFixable(item)"
                    type="button"
                    class="n-btn small mnt-fix"
                    :disabled="!!busy"
                    :aria-label="`修复 ${item.label}`"
                    :aria-busy="fixingId === item.id"
                    @click="fix(item.id)"
                  >
                    <Icon
                      v-if="fixingId === item.id"
                      name="refresh"
                      :size="11"
                      class="spinning"
                    />修复
                  </button>
                </div>
                <p v-if="expanded.has(item.id) && item.detail" class="mnt-item-detail">
                  {{ item.detail }}
                </p>
              </div>
            </template>
          </section>
        </div>

        <div v-if="log.length && !allClear" class="mnt-log" aria-live="polite">
          <p class="n-label mnt-log-title">修复结果</p>
          <p v-for="(line, index) in log" :key="index" class="mnt-log-line">{{ line }}</p>
        </div>
      </template>
      <div class="modal-actions mnt-dialog-footer">
        <button
          type="button"
          class="n-btn mnt-text-button"
          :disabled="!!busy"
          :aria-busy="busy === 'scan'"
          @click="scan"
        >
          <Icon v-if="busy === 'scan'" name="refresh" :size="12" class="spinning" />{{
            busy === 'scan' ? '正在检测…' : '重新检测'
          }}
        </button>
        <button
          v-if="fixableCount && !allClear"
          type="button"
          class="n-btn primary mnt-primary-button"
          :disabled="!!busy"
          :aria-busy="busy === 'all'"
          @click="fixAll"
        >
          <Icon v-if="busy === 'all'" name="refresh" :size="12" class="spinning" />{{
            busy === 'all' ? `修复中… ${Math.floor(percent)}%` : `全部修复（${fixableCount} 项）`
          }}
        </button>
      </div>
    </div>
  </Modal>
</template>
