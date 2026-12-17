import { beforeEach, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createMemoryHistory, createRouter } from 'vue-router'
import Workbench from '../src/features/workbench/Workbench.vue'

/* 主工作台只经 ChatGPT 适配接口（atelier-chatgpt/）读取；各标签默认时段沿用原用量页；
   筛选条件同时用于列表与导出。 */
const bridge = vi.hoisted(() => ({ requests: [] as { method: string; path: string }[] }))
vi.mock('@tauri-apps/api/core', () => ({
  isTauri: () => true,
  invoke: async (command: string, args: { method: string; path: string }) => {
    if (command === 'engine_ready') return null
    bridge.requests.push({ method: args.method, path: args.path })
    if (args.path.includes('requests/export'))
      return { status: 200, data: { path: '~/Downloads/chatgpt.csv', rows: 2 } }
    if (args.path.includes('usage/requests'))
      return {
        status: 200,
        data: {
          rows: [
            {
              route_id: 1,
              t: '2026-12-17T02:00:00Z',
              model: 'gpt-5.5',
              in: 10,
              out: 2,
              cache_read: 40,
              status: 200,
              priced: true,
              cost: 0.01,
            },
            {
              route_id: 2,
              t: '2026-12-17T03:00:00Z',
              model: 'gpt-5.5',
              in: 10,
              out: 0,
              cache_read: 0,
              status: 429,
              error: 'rate limited',
            },
          ],
          offset: 0,
          total: 2,
          calls: 2,
          errors: 1,
          input: 20,
          output: 2,
          cache_read: 40,
          cache_write: 0,
          reasoning: 0,
          cost: 0.01,
          unpriced: 1,
        },
      }
    return { status: 200, data: [] }
  },
}))

beforeEach(() => {
  bridge.requests = []
})

async function open(path: string, tab: 'usage' | 'requests' | 'sessions' | 'context') {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [{ path: '/:pathMatch(.*)*', component: { template: '<p />' } }],
  })
  await router.push(path)
  const wrapper = mount(Workbench, { props: { tab }, global: { plugins: [router] } })
  await flushPromises()
  return { wrapper, router }
}

it('reads the requests tab through the ChatGPT-only adapter and exports the same filter', async () => {
  const { wrapper } = await open('/workbench/requests', 'requests')
  const tabs = wrapper.findAll('nav[aria-label="主工作台目录"] a')
  expect(tabs.map((t) => t.text())).toEqual(['概览', '请求', '会话', '上下文'])
  expect(tabs.map((t) => t.attributes('aria-current'))).toEqual([
    undefined,
    'page',
    undefined,
    undefined,
  ])
  expect(wrapper.text()).toContain('仅统计 ChatGPT 账号记录')
  expect(bridge.requests[0]!.path).toBe(
    '/api/atelier-chatgpt/usage/requests?period=today&offset=0&limit=50',
  )
  expect(wrapper.findAll('tbody tr')).toHaveLength(2)
  await wrapper
    .findAll('button')
    .find((b) => b.text() === '失败')!
    .trigger('click')
  await flushPromises()
  expect(bridge.requests.at(-1)!.path).toBe(
    '/api/atelier-chatgpt/usage/requests?period=today&failed=1&offset=0&limit=50',
  )
  await wrapper
    .findAll('button')
    .find((b) => b.text() === '导出 CSV')!
    .trigger('click')
  await flushPromises()
  expect(bridge.requests.at(-1)).toEqual({
    method: 'POST',
    path: '/api/atelier-chatgpt/usage/requests/export?period=today&failed=1',
  })
  expect(wrapper.text()).toContain('已导出 2 行到 ~/Downloads/chatgpt.csv')
  expect(bridge.requests.every((r) => r.path.startsWith('/api/atelier-chatgpt/'))).toBe(true)
  wrapper.unmount()
})

it('keeps the original default periods and links the scoped console page', async () => {
  const { wrapper } = await open('/workbench/context', 'context')
  expect(bridge.requests[0]!.path).toBe('/api/atelier-chatgpt/tune?days=7')
  const periods = wrapper.findAll('[aria-label="统计时段"] button').map((b) => b.text())
  expect(periods).toEqual(['今天', '7 天', '30 天'])
  const console = wrapper.findAll('a').find((a) => a.text() === '在引擎控制台查看完整用量页')!
  expect(console.attributes('href')).toContain(
    '/gateway/console?view=usage&tab=context&scope=chatgpt',
  )
  wrapper.unmount()
  bridge.requests = []
  const sessions = await open('/workbench/sessions', 'sessions')
  expect(bridge.requests[0]!.path).toBe('/api/atelier-chatgpt/sessions/overview?days=30')
  sessions.wrapper.unmount()
})
