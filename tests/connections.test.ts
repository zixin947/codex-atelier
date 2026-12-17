import { beforeEach, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createMemoryHistory, createRouter } from 'vue-router'
import AgentRow from '../src/features/connections/AgentRow.vue'
import { arrangeAgents, statusLine } from '../src/features/connections/agentFields'
import type { AgentField, EngineAgent } from '../src/types/engine'

/* 模型与连接：Agent 列表是主体，在用的排前面、可接入的直接列出；写入 Agent 配置的操作在未接入时必须先确认。 */
const bridge = vi.hoisted(() => ({ requests: [] as { method: string; path: string }[] }))

vi.mock('@tauri-apps/api/core', () => ({
  isTauri: () => true,
  invoke: async (command: string, args?: { method: string; path: string }) => {
    if (command === 'engine_ready') return null
    if (command === 'engine_request' && args) {
      bridge.requests.push({ method: args.method, path: args.path })
      return { status: 200, data: { agents: [] } }
    }
    throw new Error(`unexpected ${command}`)
  },
}))

beforeEach(() => {
  bridge.requests = []
  document.body.innerHTML = ''
  HTMLDialogElement.prototype.showModal ??= function (this: HTMLDialogElement) {
    this.setAttribute('open', '')
  }
})

const model: AgentField = {
  key: 'model',
  label: 'model',
  value: '',
  options: [
    { value: 'own-pro', label: 'Own Pro', group: 'Codex' },
    { value: 'magpie/group/daily', label: '日常编码', group: 'Routing groups', ref: 'group/daily' },
  ],
}
const agent = (id: string, extra: Partial<EngineAgent> = {}): EngineAgent => ({
  id,
  name: id.toUpperCase(),
  path: `~/.${id}/config`,
  fields: [model],
  ...extra,
})

it('lists agents in use first and every connectable one after them, folding only cli-less and hidden ones', () => {
  const groups = arrangeAgents(
    [
      agent('a', { cliMissing: true }),
      agent('b'),
      agent('c', { wired: true }),
      agent('d', { drift: { kind: 'replaced' } }),
      agent('e', { wired: true }),
    ],
    { agentOrder: ['e', 'c'], agentsHidden: ['e'] },
  )
  expect(groups.used.map((a) => a.id)).toEqual(['c', 'd'])
  expect(groups.ready.map((a) => a.id)).toEqual(['b'])
  expect(groups.missing.map((a) => a.id)).toEqual(['a'])
  expect(groups.hidden.map((a) => a.id)).toEqual(['e'])
  expect(groups.guiding).toBe(false)
  expect(arrangeAgents([agent('x'), agent('y')]).guiding).toBe(true)
})

it('says where an agent stands in one line, warning while running copies keep the old list', () => {
  expect(statusLine(agent('codex', { wired: true, stale: 3 }))).toEqual({
    text: '已接入 · 3 个运行中的 CODEX 待重开',
    tone: 'caution',
  })
  expect(statusLine(agent('codex', { wired: true })).tone).toBe('signal')
  expect(statusLine(agent('codex', { source: 'chatgpt' })).text).toBe(
    '未接入 · 已用 ChatGPT 登录，接入后 OpenAI 的模型仍可用',
  )
  expect(statusLine(agent('opencode', { source: 'providers:2' })).text).toBe(
    '未接入 · 已有 2 个它自己的供应商',
  )
  expect(statusLine(agent('pi', { cliMissing: true })).tone).toBe('muted')
})

async function rowWith(target: EngineAgent) {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [{ path: '/:p(.*)*', component: { template: '<i />' } }],
  })
  const wrapper = mount(AgentRow, {
    props: { agent: target, open: false, hidden: false },
    attachTo: document.body,
    global: { plugins: [router] },
  })
  await flushPromises()
  return wrapper
}

it('asks before a model pick connects an agent, and writes nothing until confirmed', async () => {
  const wrapper = await rowWith(agent('codex'))
  await wrapper.find('.pick.main select').setValue('magpie/group/daily')
  expect(bridge.requests).toEqual([])
  const dialog = document.querySelector('dialog[open]') as HTMLElement
  expect(dialog.textContent).toContain('接入 CODEX')
  expect(dialog.textContent).toContain('日常编码')
  ;[...dialog.querySelectorAll('button')].find((b) => b.textContent?.trim() === '接入')!.click()
  await flushPromises()
  expect(bridge.requests).toEqual([{ method: 'POST', path: '/api/set' }])
  wrapper.unmount()
})

it("names an agent's own model as a model change, not a connection", async () => {
  const wrapper = await rowWith(agent('codex'))
  await wrapper.find('.pick.main select').setValue('own-pro')
  const dialog = document.querySelector('dialog[open]') as HTMLElement
  expect(dialog.textContent).toContain('修改 CODEX 的主模型')
  expect(dialog.textContent).toContain('不经过本机网关')
  ;[...dialog.querySelectorAll('button')].find((b) => b.textContent?.trim() === '取消')!.click()
  await flushPromises()
  expect(bridge.requests).toEqual([])
  expect((wrapper.find('.pick.main select').element as HTMLSelectElement).value).toBe('')
  wrapper.unmount()
})

it('changes the model of a connected agent at once', async () => {
  const wrapper = await rowWith(
    agent('codex', { wired: true, fields: [{ ...model, value: 'magpie/group/daily' }] }),
  )
  await wrapper.find('.pick.main select').setValue('own-pro')
  await flushPromises()
  expect(document.querySelector('dialog[open]')).toBeNull()
  expect(bridge.requests).toEqual([{ method: 'POST', path: '/api/set' }])
  wrapper.unmount()
})
