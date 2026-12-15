import type { RepairStage } from '../../types/maintenance'

/* 修复进度条的阶段模型。阶段由后端事件推进（见 native_manager::RepairStage），
   「生成计划」对应前端的预览调用。每段的区间按真实 Desktop 实测耗时分配；
   段内用双曲线趋近让进度条持续移动，但不会越过下一阶段的起点，
   也就是说只有后端真的进入下一阶段，进度才会跨段。 */

export type RepairStep = 'plan' | RepairStage

export interface StepSpec {
  id: RepairStep
  label: string
  hint: string
  from: number
  to: number
  /** 段内趋近的时间常数（秒）：经过 tau 秒走完本段一半。 */
  tau: number
}

const QUIET_STEPS: StepSpec[] = [
  { id: 'plan', label: '生成计划', hint: '读取当前状态，核对修复差异', from: 0, to: 16, tau: 1.2 },
  {
    id: 'quiet',
    label: '关闭客户端',
    hint: '正在让 ChatGPT 优雅退出，等待写入方静默',
    from: 16,
    to: 62,
    tau: 4,
  },
  {
    id: 'write',
    label: '备份写入',
    hint: '先备份原始字节，再写入修复',
    from: 62,
    to: 76,
    tau: 0.8,
  },
  {
    id: 'settle',
    label: '校验恢复',
    hint: '读回校验并提交，恢复 ChatGPT',
    from: 76,
    to: 93,
    tau: 1,
  },
  { id: 'report', label: '复检', hint: '重新诊断，确认修复结果', from: 93, to: 99, tau: 0.4 },
]

const DIRECT_STEPS: StepSpec[] = [
  { id: 'plan', label: '生成计划', hint: '读取当前状态，核对修复差异', from: 0, to: 30, tau: 0.8 },
  {
    id: 'write',
    label: '备份写入',
    hint: '先备份原始字节，再写入修复',
    from: 30,
    to: 80,
    tau: 0.6,
  },
  { id: 'report', label: '复检', hint: '重新诊断，确认修复结果', from: 80, to: 99, tau: 0.4 },
]

/* 对齐 fix_requires_quiet_window：只有两项残留清理不需要静默窗口；
   目录写入检查走独立的探针流程，同样不停启客户端。
   不要用预览里的 requiresDesktopClosed：它表示「是否要用户手动关闭客户端」，
   由维护工具接管停启时后端会把它置为 false，即使修复照样会停启客户端。 */
const QUIET_FREE = new Set(['residual_cache', 'residual_manifest', 'codex_home_writable'])

export function needsQuietWindow(itemIds: readonly string[]) {
  return itemIds.some((id) => !QUIET_FREE.has(id))
}

export function stepsFor(quiet: boolean): StepSpec[] {
  return quiet ? QUIET_STEPS : DIRECT_STEPS
}

/* 双曲线趋近：t = tau 时走完本段一半，4·tau 时八成，之后越来越慢但一直在动，
   阶段比预期慢很多时也不会看起来卡死；上限是本段的 95%，不会越过下一阶段起点。 */
export function progressOf(steps: readonly StepSpec[], current: RepairStep, seconds: number) {
  const step = steps.find((s) => s.id === current) ?? steps[0]
  const t = Math.max(0, seconds) / step.tau
  return step.from + (step.to - step.from) * (t / (1 + t)) * 0.95
}

export const CELLS = 8

/* 当前工位点亮的格数。最后一格留给后端进入下一阶段时补满。 */
export function cellsOf(step: StepSpec, percent: number) {
  const share = (percent - step.from) / (step.to - step.from)
  return Math.min(CELLS - 1, Math.max(0, Math.floor(share * CELLS)))
}
