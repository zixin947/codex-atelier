import { onMounted, onUnmounted, ref, shallowRef } from 'vue'
import { engine, ensureEngine, messageOf } from '../../services/engine'
import type { EngineRoute, TraceState } from '../../types/engine'

const KEEP = 60

/* 网关的实时路由记录：长轮询 gateway/trace，按 seq 合并。
   断线后停在「中断」并保留上次记录，由用户点「重新连接」，不在后台反复重试。
   首次读取的历史不算新到请求，只有之后到达的才通知 onArrive（用来放货箱）。 */
export function useTrace(onArrive: (route: EngineRoute) => void) {
  const routes = shallowRef<EngineRoute[]>([])
  const totals = ref({ requests: 0, rerouted: 0, errors: 0 })
  const connected = ref(false)
  const error = ref('')
  let seq = 0
  let alive = true
  let running = false
  const known = new Map<number, EngineRoute>()

  function merge(state: TraceState, first: boolean) {
    if (state.seq < seq) known.clear()
    seq = state.seq
    if (state.totals) totals.value = state.totals
    for (const route of state.routes ?? []) {
      if (!first && !known.has(route.id)) onArrive(route)
      known.set(route.id, route)
    }
    if (state.ids) {
      const kept = new Set(state.ids)
      for (const id of known.keys()) if (!kept.has(id)) known.delete(id)
    }
    routes.value = [...known.values()].sort((a, b) => b.id - a.id).slice(0, KEEP)
  }

  async function run() {
    if (running) return
    running = true
    error.value = ''
    let first = !connected.value && !known.size
    try {
      await ensureEngine()
      while (alive) {
        const state = await engine.get<TraceState>(
          `gateway/trace?after=${seq}${first ? '' : '&wait=1'}`,
        )
        if (!alive) return
        merge(state, first)
        connected.value = true
        first = false
      }
    } catch (e) {
      if (alive) {
        connected.value = false
        error.value = messageOf(e)
      }
    } finally {
      running = false
    }
  }

  onMounted(run)
  onUnmounted(() => {
    alive = false
  })
  return { routes, totals, connected, error, reconnect: run }
}

export function routeState(route: EngineRoute): 'flight' | 'ok' | 'failed' | 'canceled' {
  if (!route.done) return 'flight'
  if (route.canceled) return 'canceled'
  return (route.status ?? 0) >= 400 || !route.status ? 'failed' : 'ok'
}

export const seconds = (ms?: number) => (ms ? `${(ms / 1000).toFixed(2)} s` : '—')

export const clock = (value: string) =>
  new Date(value).toLocaleTimeString('zh-CN', {
    hour: '2-digit',
    minute: '2-digit',
    second: '2-digit',
  })

/* 引擎自己发出的请求（例如路由组的难度分类）在记录里以 magpie 署名。 */
export const agentLabel = (agent?: string) =>
  !agent ? '未知' : agent === 'magpie' ? '引擎内部' : agent
