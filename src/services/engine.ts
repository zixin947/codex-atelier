import { invoke, isTauri } from '@tauri-apps/api/core'

/* 路由引擎的管理接口。请求经 Rust 命令 `engine_request` 转发：认证材料留在 Rust 侧，
   前端只认路径与 JSON，且只能访问 `/api/` 下的地址。 */

interface Reply {
  status: number
  data: unknown
}

export class EngineError extends Error {
  readonly code: string
  readonly detail: Record<string, unknown>
  constructor(message: string, code: string, detail: Record<string, unknown>) {
    super(message)
    this.code = code
    this.detail = detail
  }
}

const reasons: Record<string, string> = {
  no_models: '这个 Agent 还没有可用模型。先在「供应商」里启用至少一个模型。',
  all_hidden: '可用模型都被隐藏了。先在模型清单里显示至少一个。',
  config_blocked: '配置文件当前不可写，引擎没有改动它。',
  runtime_unavailable: '引擎当前不可用，请稍后重试。',
}

async function request<T>(method: 'GET' | 'POST', path: string, body?: unknown): Promise<T> {
  const reply = await invoke<Reply>('engine_request', {
    method,
    path: `/api/${path}`,
    body: body ?? null,
  })
  if (reply.status >= 200 && reply.status < 300) return reply.data as T
  const detail =
    reply.data && typeof reply.data === 'object' ? (reply.data as Record<string, unknown>) : {}
  const code = typeof detail.code === 'string' ? detail.code : ''
  const said = typeof detail.error === 'string' ? detail.error : String(reply.data ?? '').trim()
  throw new EngineError(
    reasons[code] ?? (said ? `引擎未接受这次操作：${said}` : `引擎返回 HTTP ${reply.status}。`),
    code,
    detail,
  )
}

export const engine = {
  get: <T>(path: string) => request<T>('GET', path),
  post: <T = unknown>(path: string, body: unknown = {}) => request<T>('POST', path, body),
}

/* 进入页面时确认引擎可用：读不到才启动，并发进入只启动一次。失败如实抛出，不自动重试。

   副作用边界（见 src-tauri/src/gateway/mod.rs `gateway_start`）：`management: true` 只启动
   管理界面所需的本机引擎，不写 ~/.codex/config.toml，不接管 Codex 现有请求走向。 */
let starting: Promise<void> | null = null
export function ensureEngine(): Promise<void> {
  if (!isTauri())
    return Promise.reject(
      new Error('打开 Atelier 桌面应用才能查看本页；浏览器预览不连接本机引擎。'),
    )
  starting ??= (async () => {
    try {
      await invoke('engine_ready')
    } catch {
      await invoke('gateway_start', { management: true })
      await invoke('engine_ready')
    }
  })().finally(() => {
    starting = null
  })
  return starting
}

export function messageOf(error: unknown): string {
  return error instanceof Error ? error.message : String(error)
}
