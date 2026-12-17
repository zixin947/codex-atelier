import type { EngineProvider } from '../../types/engine'

/* 引擎的保存接口是整条覆盖：下面这些字段省略就会被清空，所以保存任何一处改动时，
   其余字段都要按读到的原值带回去。没列出的高级项（证书、账号上限、密钥等）省略即保留。 */
export interface ProviderChanges {
  id?: string
  name?: string
  chat?: string
  responses?: string
  anthropic?: string
  gemini?: string
  decide?: string
  headers?: Record<string, string>
  proxy?: string
  models?: string[]
  noModels?: boolean
  bestInFamily?: boolean
  unlisted?: boolean
  routing?: string
  affinity?: string
  sink?: boolean
  maxConcurrency?: number | null
  maxRPM?: number | null
  priceRate?: number | null
}

export function providerSaveBody(provider: EngineProvider, changes: ProviderChanges) {
  return {
    id: provider.id,
    from: provider.id,
    name: provider.name,
    preset: provider.preset,
    key: '',
    chat: provider.chat,
    responses: provider.responses,
    anthropic: provider.anthropic,
    gemini: provider.gemini ?? '',
    decide: provider.decide ?? '',
    catalog: provider.catalog,
    headers: provider.headers ?? {},
    fallback: provider.fallback ?? [],
    models: provider.chosen,
    noModels: provider.noModels,
    bestInFamily: provider.bestInFamily,
    unlisted: provider.unlisted,
    searches: provider.searches,
    pinUpstream: provider.pinUpstream,
    unredacted: provider.unredacted,
    countFree: !!provider.countFree,
    billing: provider.billing ?? '',
    modelsURL: provider.modelsURL ?? '',
    balanceURL: provider.balanceURL ?? '',
    balancePath: provider.balancePath ?? '',
    balanceMethod: provider.balanceMethod ?? '',
    ...changes,
  }
}

/* 「名称: 值」逐行书写的请求头。返回第一处写错的行，由表单指出来。 */
export function parseHeaders(text: string): { headers: Record<string, string>; bad?: string } {
  const headers: Record<string, string> = {}
  for (const raw of text.split('\n')) {
    const line = raw.trim()
    if (!line) continue
    const at = line.indexOf(':')
    if (at < 1 || !line.slice(at + 1).trim()) return { headers, bad: line }
    headers[line.slice(0, at).trim()] = line.slice(at + 1).trim()
  }
  return { headers }
}

export function formatHeaders(headers?: Record<string, string>): string {
  return Object.entries(headers ?? {})
    .map(([name, value]) => `${name}: ${value}`)
    .join('\n')
}

export const protocolNames: Record<string, string> = {
  chat: 'Chat',
  responses: 'Responses',
  anthropic: 'Messages',
  gemini: 'Gemini',
  decide: 'Decide',
}

export function protocolsOf(provider: EngineProvider): string[] {
  return (['responses', 'chat', 'anthropic', 'gemini', 'decide'] as const)
    .filter((key) => provider[key])
    .map((key) => protocolNames[key]!)
}

/* 调度策略：键是引擎的取值，名称与说明由 Atelier 书写。 */
export const routings = [
  { id: '', name: '智能', help: '先用首选，余量不足时换到余量最多的一个。' },
  { id: 'order', name: '顺序', help: '固定从第一个开始，前一个接不了才换下一个。' },
  { id: 'rotate', name: '轮转', help: '每个请求依次换下一个。' },
  { id: 'usage', name: '最少使用', help: '优先用量最低的一个。' },
  { id: 'pace', name: '匀速', help: '按距离重置的时间匀着用，减少重置时剩下的额度。' },
  { id: 'weight', name: '按权重', help: '按每把密钥的权重分配请求数。' },
  { id: 'drain', name: '用尽再换', help: '用完一个再换下一个，之后不回头。' },
]

export const affinities = [
  { id: '', name: '自动', help: '由引擎判断何时保持同一把密钥。' },
  { id: 'session', name: '整段会话', help: '同一会话始终走同一把密钥，利于命中缓存。' },
  { id: 'turn', name: '单轮', help: '同一轮内不换，下一轮重新挑选。' },
  { id: 'strict', name: '严格', help: '绑定后不再更换，接不了就报错。' },
  { id: 'off', name: '不保持', help: '每个请求都重新挑选。' },
]
