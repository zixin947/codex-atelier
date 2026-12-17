import { expect, it, vi } from 'vitest'
import bootstrap from '../src/features/console/console-chatgpt-scope.js?raw'

/* 引擎控制台的用量页只读 ChatGPT 账号：原页面的 /api/ 请求与下载链接都改到适配接口。 */
it('scopes original API requests even when WebView storage is unavailable', async () => {
  const fetch = vi.fn(async (_input: string | Request) => ({}))
  const window = { fetch }
  const clicked = vi.fn()
  class Anchor {
    href = '/api/usage/requests.csv'
    click() {
      clicked(this.href)
    }
  }
  const run = new Function(
    'window',
    'document',
    'location',
    'localStorage',
    'Request',
    'HTMLAnchorElement',
    bootstrap,
  )
  run(
    window,
    { addEventListener: vi.fn() },
    { href: 'magpie://localhost/?tab=context', protocol: 'magpie:', host: 'localhost' },
    {
      setItem() {
        throw new Error('SecurityError')
      },
    },
    Request,
    Anchor,
  )
  new Anchor().click()
  expect(clicked).toHaveBeenCalledWith('magpie://localhost/api/atelier-chatgpt/usage/requests.csv')
  await window.fetch('/api/usage?period=week')
  await window.fetch('https://example.invalid/api/usage')
  expect(fetch.mock.calls[0]?.[0]).toBe('magpie://localhost/api/atelier-chatgpt/usage?period=week')
  expect(fetch.mock.calls[1]?.[0]).toBe('https://example.invalid/api/usage')
})
