import type { AgentArrangement, AgentField, EngineAgent } from '../../types/engine'

/* Agent 配置项的中文名。只列出 Atelier 页面里直接编辑的选择项，
   其余配置（登录方式、记忆、状态栏等）在引擎控制台修改。 */
export const fieldNames: Record<string, string> = {
  model: '主模型',
  effort: '推理强度',
  small: '轻量模型',
  compact_model: '压缩模型',
  subagent_model: '子代理模型',
  subagent_effort: '子代理推理强度',
  opus: 'Opus 档模型',
  sonnet: 'Sonnet 档模型',
  haiku: 'Haiku 档模型',
  fable: 'Fable 档模型',
  opus_effort: 'Opus 档推理强度',
  sonnet_effort: 'Sonnet 档推理强度',
  haiku_effort: 'Haiku 档推理强度',
  fable_effort: 'Fable 档推理强度',
}

export const effortNames: Record<string, string> = {
  none: '不推理',
  minimal: '最低',
  low: '低',
  medium: '中',
  high: '高',
  xhigh: '很高',
  max: '最高',
}

export function editableFields(agent: EngineAgent): AgentField[] {
  return (agent.fields ?? []).filter((field) => field.key in fieldNames && field.options?.length)
}

/* 行内直接摆出的两项：主模型，以及（已接入时）推理强度；其余收进详情。 */
export function rowFields(agent: EngineAgent) {
  const fields = editableFields(agent)
  const main = fields.find((field) => field.key === 'model') ?? null
  const effort = agent.wired ? (fields.find((field) => field.key === 'effort') ?? null) : null
  const rest = fields.filter((field) => field !== main && field.key !== 'effort')
  return { main, effort, rest }
}

export const driftNames: Record<string, string> = {
  unwired: '配置文件里的模型仍指向引擎，但请求已不再经过网关。',
  replaced: '引擎设置的模型被替换成了 Agent 自己的模型。',
  bypassed: '配置正确，但最近的使用没有经过网关，可能仍在用旧配置运行。',
  unreachable: '配置里的网关地址无法访问。',
  proxied: '配置正确，但请求被系统代理转走了。',
}

export type AgentTone = 'signal' | 'caution' | 'muted'

/* 行内状态句：一句话说清现在走哪里、还差什么。 */
export function statusLine(agent: EngineAgent): { text: string; tone: AgentTone } {
  if (agent.cliMissing)
    return { text: '找到了配置，但本机没有它的命令行，暂时不能接入', tone: 'muted' }
  if (agent.drift)
    return {
      text: `配置偏移 · ${driftNames[agent.drift.kind] ?? agent.drift.kind}`,
      tone: 'caution',
    }
  if (agent.wired) {
    if (agent.appRestart || agent.appBack)
      return { text: '已接入 · 桌面应用重启后才读取新配置', tone: 'caution' }
    if (agent.stale)
      return { text: `已接入 · ${agent.stale} 个运行中的 ${agent.name} 待重开`, tone: 'caution' }
    return {
      text: agent.joined ? '已接入 · 引擎模型与它自带的模型并存' : '已接入 · 新开的会话生效',
      tone: 'signal',
    }
  }
  return { text: `未接入 · ${sourceSaid(agent)}`, tone: 'muted' }
}

/* 未接入时它现在靠什么工作：引擎给的是代号（sub、chatgpt、key、providers:N），这里换成人话。 */
function sourceSaid(agent: EngineAgent) {
  const source = agent.source ?? ''
  if (agent.failover) return '只在 ChatGPT 额度用尽时经引擎换到你的其他 ChatGPT 账号'
  if (source === 'sub') return '正在用它自己的订阅'
  if (source === 'chatgpt') return '已用 ChatGPT 登录，接入后 OpenAI 的模型仍可用'
  if (source === 'key') return '正在用它自己的 API 密钥'
  if (source.startsWith('providers:')) return `已有 ${source.slice(10)} 个它自己的供应商`
  return `用 ${agent.name} 自己的设置`
}

/* 正在使用引擎的 Agent：已接入、配置偏移或已登记。 */
export const inUse = (agent: EngineAgent) => !!(agent.wired || agent.drift || agent.added)

/* 列表分区：Agent 本身是页面主体，在用的排最前，其余可接入的直接列出；
   本机没有命令行（暂不能接入）的和手动隐藏的才折叠。顺序沿用引擎记录的 agentOrder，未记录的按发现顺序。 */
export function arrangeAgents(agents: EngineAgent[], arrangement: AgentArrangement = {}) {
  const order = arrangement.agentOrder ?? []
  const hidden = new Set(arrangement.agentsHidden ?? [])
  const rank = (agent: EngineAgent) => {
    const index = order.indexOf(agent.id)
    return index < 0 ? order.length : index
  }
  const all = agents
    .map((agent, index) => ({ agent, index }))
    .sort((x, y) => rank(x.agent) - rank(y.agent) || x.index - y.index)
    .map(({ agent }) => agent)
  const visible = all.filter((agent) => !hidden.has(agent.id))
  const used = visible.filter(inUse)
  return {
    all,
    used,
    ready: visible.filter((agent) => !inUse(agent) && !agent.cliMissing),
    missing: visible.filter((agent) => !inUse(agent) && agent.cliMissing),
    hidden: all.filter((agent) => hidden.has(agent.id)),
    guiding: used.length === 0,
  }
}
