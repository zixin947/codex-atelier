import type { AgentField, EngineAgent } from '../../types/engine'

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

export const driftNames: Record<string, string> = {
  unwired: '配置文件里的模型仍指向引擎，但请求已不再经过网关。',
  replaced: '引擎设置的模型被替换成了 Agent 自己的模型。',
  bypassed: '配置正确，但最近的使用没有经过网关，可能仍在用旧配置运行。',
  unreachable: '配置里的网关地址无法访问。',
  proxied: '配置正确，但请求被系统代理转走了。',
}
