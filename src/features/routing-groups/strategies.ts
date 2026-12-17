import type { EngineGroup } from '../../types/engine'

/* 路由组的调度策略：键是引擎的取值，名称与说明由 Atelier 书写。 */
export const groupRoutings = [
  { id: '', name: '智能', help: '按额度重置时间与余量挑选成员，快过期的额度先用。' },
  { id: 'manual', name: '手动', help: '所有请求都发给指定的一个成员。' },
  { id: 'order', name: '顺序', help: '从第一个成员开始，额度用完、被限流或失败才换下一个。' },
  { id: 'drain', name: '用尽再换', help: '用完一个再换下一个，之前的恢复后也不回头。' },
  { id: 'rotate', name: '轮转', help: '每一轮对话换下一个成员，同一轮内不换，保住缓存。' },
  { id: 'usage', name: '最少使用', help: '优先用量占比最低的成员。' },
  { id: 'pace', name: '赶在过期前', help: '优先每小时剩余最多、快要重置的订阅。' },
  { id: 'weight', name: '按权重', help: '按每个成员的权重比例分配请求。' },
  { id: 'free', name: '免费优先', help: '先用不计费的模型，用完再用计费的。' },
  { id: 'fast', name: '速度优先', help: '优先最近首字与吐字最快的成员。' },
]

export const templateNames: Record<string, { name: string; help: string }> = {
  smart: { name: '难题交强、简单交省', help: '按任务难度在强模型与便宜模型之间分流。' },
  thrifty: { name: '便宜优先', help: '先用便宜的模型，接不了再换贵的。' },
  steady: { name: '永不卡住', help: '一个成员出问题就换下一个，尽量不让请求失败。' },
}

/* 编辑器改动的字段。其余字段按读到的原样带回去。 */
export interface GroupChanges {
  id?: string
  name?: string
  members?: string[]
  off?: string[]
  routing?: string
  affinity?: string
  sink?: boolean
  noSink?: boolean
  firstToken?: number
  patience?: number
  pick?: string
}

const derived = ['ready', 'memberInfo', 'holds', 'offers', 'shared', 'patterns', 'ref', 'auto']

export function groupSaveBody(group: EngineGroup, changes: GroupChanges) {
  const kept = Object.fromEntries(Object.entries(group).filter(([key]) => !derived.includes(key)))
  return { ...kept, from: group.id, ...changes }
}

export const groupSlug = (text: string) =>
  text
    .trim()
    .toLowerCase()
    .replace(/[^a-z0-9.-]+/g, '-')
    .replace(/^-+|-+$/g, '')

export const firstTokenChoices = [
  { value: 0, name: '跟随全局默认' },
  { value: -1, name: '一直等待' },
  ...[10, 20, 30, 45, 60, 90, 120].map((value) => ({ value, name: `${value} 秒后换下一个` })),
]
export const patienceChoices = [
  { value: 0, name: '跟随全局默认' },
  { value: -1, name: '不再等待，直接报错' },
  ...[15, 30, 60, 120, 240].map((value) => ({ value, name: `最多再等 ${value} 秒` })),
]
