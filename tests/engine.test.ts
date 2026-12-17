import { beforeEach, expect, it, vi } from 'vitest'
import { defineComponent, h } from 'vue'
import { flushPromises, mount } from '@vue/test-utils'
import { createMemoryHistory, createRouter } from 'vue-router'
import { engine, ensureEngine } from '../src/services/engine'
import { useEngineResource } from '../src/shared/engine/resource'
import EngineConsole from '../src/features/console/EngineConsole.vue'

/* 引擎通道：进入页面时读不到才启动，并发进入只启动一次；失败如实报告、由用户重试；
   卸载后不再写状态；控制台地址只由白名单参数拼出。 */
const bridge = vi.hoisted(() => ({
  calls: [] as string[],
  ready: true,
  start: 'ok' as 'ok' | 'fail' | 'pending',
  release: undefined as undefined | (() => void),
  replies: [] as { status: number; data: unknown }[],
  requests: [] as unknown[],
}))

vi.mock('@tauri-apps/api/core', () => ({
  isTauri: () => true,
  invoke: async (command: string, args?: unknown) => {
    bridge.calls.push(command)
    if (command === 'engine_ready') {
      if (!bridge.ready) throw new Error('引擎未运行。')
      return null
    }
    if (command === 'gateway_start') {
      expect(args).toEqual({ management: true })
      if (bridge.start === 'fail') throw new Error('管理服务启动失败。')
      if (bridge.start === 'pending')
        await new Promise<void>((resolve) => (bridge.release = resolve))
      bridge.ready = true
      return {}
    }
    if (command === 'engine_request') {
      bridge.requests.push(args)
      return bridge.replies.shift() ?? { status: 200, data: {} }
    }
    throw new Error(`unexpected command ${command}`)
  },
}))

beforeEach(() => {
  bridge.calls = []
  bridge.ready = true
  bridge.start = 'ok'
  bridge.release = undefined
  bridge.replies = []
  bridge.requests = []
})

const starts = () => bridge.calls.filter((c) => c === 'gateway_start').length

it('uses a running engine without starting it', async () => {
  await ensureEngine()
  expect(starts()).toBe(0)
})

it('starts once on failure and tries again only when asked', async () => {
  bridge.ready = false
  bridge.start = 'fail'
  await expect(ensureEngine()).rejects.toThrow('管理服务启动失败')
  expect(starts()).toBe(1)
  bridge.start = 'ok'
  await ensureEngine()
  expect(starts()).toBe(2)
})

it('shares one start between concurrent entries', async () => {
  bridge.ready = false
  bridge.start = 'pending'
  const first = ensureEngine()
  const second = ensureEngine()
  await flushPromises()
  expect(starts()).toBe(1)
  bridge.release?.()
  await Promise.all([first, second])
  expect(starts()).toBe(1)
})

it('sends API paths and explains refusals in plain words', async () => {
  bridge.replies.push(
    { status: 200, data: { ok: true } },
    { status: 409, data: { error: 'x', code: 'no_models' } },
    { status: 400, data: 'name taken' },
  )
  await expect(engine.post('provider/save', { id: 'harbor' })).resolves.toEqual({ ok: true })
  expect(bridge.requests[0]).toEqual({
    method: 'POST',
    path: '/api/provider/save',
    body: { id: 'harbor' },
  })
  await expect(engine.post('agents/connect/codex')).rejects.toThrow('还没有可用模型')
  await expect(engine.get('groups')).rejects.toThrow('引擎未接受这次操作：name taken')
})

it('does not write state after unmount', async () => {
  let finish: (value: string) => void = () => {}
  const seen: string[] = []
  const Probe = defineComponent({
    setup() {
      const { data, error } = useEngineResource(
        () => new Promise<string>((resolve) => (finish = resolve)),
      )
      return () => {
        seen.push(`${data.value}|${error.value}`)
        return h('p')
      }
    },
  })
  const wrapper = mount(Probe)
  await flushPromises()
  const renders = seen.length
  wrapper.unmount()
  finish('late')
  await flushPromises()
  expect(seen.length).toBe(renders)
  expect(seen.every((line) => !line.startsWith('late'))).toBe(true)
})

it('builds the console address only from known parameters', async () => {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [{ path: '/:pathMatch(.*)*', component: EngineConsole }],
  })
  await router.push('/gateway/console?view=usage&tab=context&scope=chatgpt&k=leak')
  const wrapper = mount(EngineConsole, { global: { plugins: [router] } })
  await flushPromises()
  const url = new URL(wrapper.get('iframe').attributes('src')!)
  expect(url.protocol).toBe('magpie:')
  expect(Object.fromEntries(url.searchParams)).toEqual({
    view: 'usage',
    tab: 'context',
    atelierUsage: 'chatgpt',
  })
  await router.push('/gateway/console?view=javascript:alert(1)')
  await flushPromises()
  expect(new URL(wrapper.get('iframe').attributes('src')!).searchParams.get('view')).toBe('agents')
  wrapper.unmount()
})

it('reports a failed console start and retries on demand', async () => {
  bridge.ready = false
  bridge.start = 'fail'
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [{ path: '/:pathMatch(.*)*', component: EngineConsole }],
  })
  await router.push('/gateway/console?view=providers')
  const wrapper = mount(EngineConsole, { global: { plugins: [router] } })
  await flushPromises()
  expect(wrapper.find('iframe').exists()).toBe(false)
  expect(wrapper.text()).toContain('管理服务启动失败')
  expect(starts()).toBe(1)
  bridge.start = 'ok'
  const retry = wrapper.findAll('button').find((b) => b.text().includes('重试'))!
  await retry.trigger('click')
  await flushPromises()
  expect(wrapper.find('iframe').exists()).toBe(true)
  expect(starts()).toBe(2)
  wrapper.unmount()
})
