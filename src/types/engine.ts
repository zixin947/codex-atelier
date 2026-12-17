/* 路由引擎管理接口里 Atelier 页面用到的字段。引擎返回的内容更多，未列出的不代表不存在。 */

export interface EngineModel {
  id: string
  name: string
  on: boolean
  best?: boolean
  images: boolean
  efforts?: string[]
  context?: number
  free?: boolean
}

export interface ProviderKey {
  id: string
  name?: string
  masked: string
  active: boolean
  on: boolean
  weight?: number
  rest?: { why: string; until: string; error?: string }
}

export interface EngineProvider {
  id: string
  name: string
  preset: string
  host: string
  chat: string
  responses: string
  anthropic: string
  gemini?: string
  decide?: string
  catalog: string
  website: string
  keysUrl: string
  headers?: Record<string, string>
  fallback: string[]
  searches: boolean
  pinUpstream: boolean
  unredacted: boolean
  countFree?: boolean
  billing?: string
  unlisted: boolean
  modelsURL?: string
  balanceURL?: string
  balancePath?: string
  balanceMethod?: string
  proxy: string
  key: { set: boolean; masked: string; optional: boolean }
  keyList: ProviderKey[] | null
  ready: boolean
  off: boolean
  speaks?: string[]
  chosen: string[]
  models: EngineModel[] | null
  exposed: number
  noModels: boolean
  bestInFamily: boolean
  routing: string
  affinity: string
  sink?: boolean
  maxConcurrency: number | null
  maxAccounts: number | null
  queueLimit?: number
  queueWait?: number
  maxRPM?: number
  priceRate?: number
  groups?: Record<string, string[]>
  fetched?: string
  listError?: string
  account?: {
    agent: string
    agentName: string
    logins?: ProviderLogin[]
  }
  agents: { id: string; name: string; current: boolean }[]
}

export interface ProviderLogin {
  id?: string
  user: string
  plan?: string
  active?: boolean
  on?: boolean
  expired?: boolean
}

export interface ProviderPreset {
  id: string
  name: string
  kind: 'vendor' | 'relay' | 'local' | 'remote'
  chat?: string
  responses?: string
  anthropic?: string
  decide?: string
  website?: string
  keysUrl?: string
  note?: string
  noKey?: boolean
  endpoint?: string
  endpointHint?: string
  vertex?: boolean
  accessKey?: boolean
  zhipuTeam?: boolean
  regions?: PresetRegion[]
  regionLabel?: string
  added: boolean
}

export interface PresetRegion {
  id: string
  name: string
  chat?: string
  responses?: string
  anthropic?: string
  decide?: string
}

export interface GatewayCall {
  id: number
  time: string
  agent: string
  model: string
  provider: string
  from: string
  to: string
  status: number
  ms: number
  error?: string
  usage?: { input?: number; output?: number; cache_read?: number; served?: string }
}

export interface GatewayRoutingGroup {
  id: string
  name: string
  providers: string[]
  members: string[]
}

export interface EngineGateway {
  url: string
  lan: boolean
  lanURLs?: string[]
  running: boolean
  mine: boolean
  paused?: boolean
  version?: string
  models: number
  calls: GatewayCall[] | null
  groups: GatewayRoutingGroup[] | null
  archive: { on: boolean; folder: string; cap: number }
}

export interface ProvidersState {
  providers: EngineProvider[]
  presets: ProviderPreset[]
  gateway: EngineGateway
  moved?: { agent: string; name?: string; from?: string; to?: string }[]
}

export interface TestResult {
  protocol: string
  ok: boolean
  status?: number
  ms: number
  model?: string
  error?: string
}

export interface GroupMember {
  id: string
  ready: boolean
  provider?: string
  name?: string
  model?: string
  on: number
  group?: boolean
  providerOff?: boolean
}

/* 引擎的路由组。保存时整组带回，未列出的字段（分流规则、匹配模式等）也随之保留。 */
export interface EngineGroup {
  id: string
  name: string
  members: string[]
  routing?: string
  affinity?: string
  sink?: boolean
  noSink?: boolean
  firstToken?: number
  patience?: number
  off?: string[]
  match?: string[]
  rules?: unknown[]
  classifier?: string
  auto?: boolean
  ready: boolean
  memberInfo: GroupMember[] | null
  ref: string
  [field: string]: unknown
}

export interface GroupModel {
  id: string
  name: string
  provider: string
  providerName: string
}

export interface GroupsState {
  groups: EngineGroup[]
  models: GroupModel[] | null
  found: boolean
  skip: string[] | null
  skippable: { id: string; name: string }[] | null
  templates: { kind: string; group: { name: string; members: string[] | null }; why?: string }[]
  defaults: { sink: boolean; firstToken: number; patience: number }
}

export interface CallerKey {
  id: string
  name: string
  off?: boolean
  lan?: boolean
  masked?: string
  models?: string[]
  readOnly?: boolean
}

export interface CallerKeysState {
  keys: CallerKey[]
  secret?: string
}

export interface AgentOption {
  value: string
  label?: string
  note?: string
  group?: string
  /* 有值表示这是引擎里的模型（经本机网关）；没有则是 Agent 自带的模型。 */
  ref?: string
}

export interface AgentField {
  key: string
  label: string
  value: string
  options: AgentOption[] | null
}

export interface EngineAgent {
  id: string
  name: string
  path: string
  fields: AgentField[] | null
  drift?: { kind: string }
  wired?: boolean
  joined?: boolean
  source?: string
  stale?: number
  appRestart?: { since: string }
  appBack?: boolean
  cliMissing?: boolean
  failover?: boolean
  added?: boolean
  models?: { shown: number; listed: number; by?: { name: string; n: number }[] }
}

/* Agent 列表的排列：引擎设置里记录的顺序与手动隐藏，只影响本页显示，不改 Agent 配置。 */
export interface AgentArrangement {
  agentOrder?: string[]
  agentsHidden?: string[]
  agentsShown?: string[]
}

export interface AgentsState {
  agents: EngineAgent[]
  connected?: { how?: string }
  settings?: AgentArrangement
  served?: number
}

/* 本机命令行与桌面应用的版本，`agents/cli` 返回；查得慢的稍后补齐。 */
export interface AgentCli {
  version?: string
  app?: string
  offPath?: boolean
}

export interface AgentCliState {
  agents: Record<string, AgentCli>
  pending?: boolean
}

/* 本机没有、引擎认识的 Agent，附官方安装命令，`agents/install` 返回。 */
export interface AgentInstall {
  id: string
  name: string
  commands: { via: string; command: string }[]
}

export interface FileChange {
  path: string
  created?: boolean
  removed?: boolean
  lines?: { op?: string; text: string; was?: string }[]
}

export interface RouteTry {
  id: string
  model?: string
  start: string
  done: boolean
  status?: number
  ms?: number
  ttft?: number
  fail?: string
  error?: string
  served?: string
}

export interface EngineRoute {
  seq: number
  id: number
  time: string
  agent: string
  model: string
  provider?: string
  group?: { id: string; ref: string; name: string; routing?: string }
  order?: { id: string; provider: string; name: string; model?: string }[]
  tries: RouteTry[] | null
  done: boolean
  status?: number
  ms?: number
  ttft?: number
  tokens?: number
  error?: string
  canceled?: boolean
  cost?: number
}

export interface TraceState {
  seq: number
  totals?: { requests: number; rerouted: number; errors: number }
  ids?: number[] | null
  mine: boolean
  routes: EngineRoute[] | null
}

export interface RouteHistory {
  days: { day: string; requests: number }[] | null
  routes: EngineRoute[] | null
}

export interface UsageTotals {
  calls: number
  errors: number
  input: number
  output: number
  cache_read: number
  cache_write: number
  reasoning: number
  cost: number
  unpriced: number
  timed?: number
  ttft_ms?: number
  up_bytes?: number
  down_bytes?: number
}

export interface UsageBucket extends UsageTotals {
  label: string
  time: string
}

export interface UsageGroup extends UsageTotals {
  id: string
  name: string
  sub?: string
  model?: string
  account?: string
}

export interface UsagePage extends UsageTotals {
  period: string
  bucket: string
  series: UsageBucket[] | null
  models: UsageGroup[] | null
  accounts: UsageGroup[] | null
  sessionCount: number
}

export interface LedgerRow {
  route_id: number
  t: string
  model: string
  req?: string
  providerAccount?: string
  in: number
  out: number
  cache_read: number
  reasoning?: number
  effort?: string
  ms?: number
  ttft_ms?: number
  status: number
  error?: string
  session?: string
  cost?: number
  priced?: boolean
}

export interface LedgerPage extends UsageTotals {
  rows: LedgerRow[] | null
  offset: number
  total: number
}

export interface QuotaWindow {
  name: string
  used: number
  unlimited?: boolean
  resetsAt?: string
  display?: string
}

export interface QuotaCard {
  user?: string
  plan?: string
  windows: QuotaWindow[] | null
  error?: string
}

export interface SessionSummary {
  key: string
  id: string
  title: string
  cwd?: string
  last: string
  input: number
  output: number
  cache_read: number
  cache_write: number
  cost: number
  priced: boolean
  active: number
  models: string[] | null
  prompts: number
  tool_calls: number
}

export interface SessionOverview {
  count: number
  median: number
  p90: number
  days: number[] | null
  top: Record<'tokens' | 'cost' | 'active', SessionSummary[] | null> | null
  tools?: { calls: number; sessions: number }
}

export interface TuneAdvice {
  knob: string
  setting: { value?: string; source?: string; locked?: string; ours?: boolean }
  compact?: {
    model: string
    current: number
    window: number
    best: number
    cost: number
    low: number
  }
  few?: boolean
}

export interface TuneState {
  days: number
  agents: { agent: string; calls: number; advice: TuneAdvice[] | null }[] | null
  gateway?: boolean
}
