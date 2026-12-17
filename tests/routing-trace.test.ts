import { expect, it, vi } from 'vitest'
import { defineComponent, h } from 'vue'
import { flushPromises, mount } from '@vue/test-utils'
import { useTrace } from '../src/features/routing/trace'
import type { EngineRoute } from '../src/types/engine'

/* 实时路由：首次读到的历史不当作新请求（不放货箱）；之后到达的才通知；
   引擎回报的 ids 之外的记录移除；断线停在中断态，不在后台重试。 */
const bridge = vi.hoisted(() => ({
  paths: [] as string[],
  replies: [] as (() => Promise<unknown>)[],
}))
vi.mock('@tauri-apps/api/core', () => ({
  isTauri: () => true,
  invoke: async (command: string, args: { path?: string }) => {
    if (command === 'engine_ready') return null
    bridge.paths.push(args.path!)
    const next = bridge.replies.shift()
    return next ? next() : new Promise(() => {})
  },
}))

const route = (id: number, done = true): EngineRoute =>
  ({
    seq: id,
    id,
    time: '2026-12-17T10:00:00Z',
    agent: 'codex',
    model: 'group/daily',
    tries: [],
    done,
    status: 200,
  }) as EngineRoute
const ok = (data: unknown) => async () => ({ status: 200, data })

it('announces only requests that arrive after the first read', async () => {
  bridge.replies = [
    ok({
      seq: 2,
      ids: [1, 2],
      mine: true,
      routes: [route(1), route(2)],
      totals: { requests: 2, rerouted: 0, errors: 0 },
    }),
    ok({ seq: 3, ids: [2, 3], mine: true, routes: [route(3, false)] }),
    async () => ({ status: 503, data: 'gateway restarting' }),
  ]
  const arrived: number[] = []
  let state!: ReturnType<typeof useTrace>
  const Probe = defineComponent({
    setup() {
      state = useTrace((r) => arrived.push(r.id))
      return () => h('p')
    },
  })
  const wrapper = mount(Probe)
  await flushPromises()
  expect(bridge.paths[0]).toBe('/api/gateway/trace?after=0')
  expect(bridge.paths[1]).toBe('/api/gateway/trace?after=2&wait=1')
  expect(arrived).toEqual([3])
  expect(state.routes.value.map((r) => r.id)).toEqual([3, 2])
  expect(state.totals.value.requests).toBe(2)
  expect(state.connected.value).toBe(false)
  expect(state.error.value).toContain('gateway restarting')
  // 没有自动重连：三次读取之后不再发请求。
  expect(bridge.paths).toHaveLength(3)
  wrapper.unmount()
})
