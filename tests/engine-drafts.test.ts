import { expect, it } from 'vitest'
import { providerSaveBody } from '../src/features/providers/draft'
import { groupSaveBody } from '../src/features/routing-groups/strategies'
import type { EngineGroup, EngineProvider } from '../src/types/engine'

/* 引擎的保存接口按整条记录覆盖：页面只改一个字段时，其余字段必须原样带回。 */
it('passes every overwritten provider field through when one setting changes', () => {
  const provider = {
    id: 'harbor',
    name: '港口',
    preset: 'openai-compatible',
    chat: 'https://h.example/v1',
    responses: 'https://h.example/v1',
    anthropic: '',
    gemini: 'https://h.example/gemini',
    decide: 'https://h.example/decide',
    catalog: 'relay',
    headers: { 'X-Probe': '1' },
    fallback: ['north'],
    chosen: ['demo-large'],
    noModels: false,
    bestInFamily: false,
    unlisted: true,
    searches: true,
    pinUpstream: true,
    unredacted: true,
    countFree: true,
    billing: 'plan',
    modelsURL: 'https://h.example/models',
    balanceURL: 'https://h.example/balance',
    balancePath: 'data.left',
    balanceMethod: 'GET',
  } as unknown as EngineProvider
  const body = providerSaveBody(provider, { name: '港口·改名' })
  expect(body).toMatchObject({
    id: 'harbor',
    from: 'harbor',
    name: '港口·改名',
    key: '',
    gemini: 'https://h.example/gemini',
    decide: 'https://h.example/decide',
    headers: { 'X-Probe': '1' },
    fallback: ['north'],
    models: ['demo-large'],
    unlisted: true,
    searches: true,
    pinUpstream: true,
    unredacted: true,
    countFree: true,
    billing: 'plan',
    modelsURL: 'https://h.example/models',
    balanceURL: 'https://h.example/balance',
    balancePath: 'data.left',
    balanceMethod: 'GET',
  })
})

it('sends the whole routing group back, without fields the engine derives', () => {
  const group = {
    id: 'light',
    name: '轻量任务',
    routing: 'rotate',
    members: ['harbor/demo-small'],
    note: '保留',
    rules: [{ match: 'title', to: 'harbor/demo-small' }],
    classifier: { by: 'harbor/demo-small' },
    weights: { 'harbor/demo-small': 3 },
    firstToken: 30,
    ready: true,
    memberInfo: [{}],
    holds: [],
    offers: [],
    shared: false,
    patterns: [],
    ref: 'group/light',
    auto: false,
  } as unknown as EngineGroup
  const body = groupSaveBody(group, { routing: 'order' })
  expect(body).toEqual({
    id: 'light',
    from: 'light',
    name: '轻量任务',
    routing: 'order',
    members: ['harbor/demo-small'],
    note: '保留',
    rules: [{ match: 'title', to: 'harbor/demo-small' }],
    classifier: { by: 'harbor/demo-small' },
    weights: { 'harbor/demo-small': 3 },
    firstToken: 30,
  })
})
