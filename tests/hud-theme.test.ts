import { beforeEach, afterEach, expect, it, vi } from 'vitest'
import { mount, flushPromises } from '@vue/test-utils'
import { createPinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import App from '../src/App.vue'

beforeEach(() => {
  vi.stubGlobal('matchMedia', () => Object.assign(new EventTarget(), { matches: false }))
  Object.defineProperty(Element.prototype, 'animate', {
    configurable: true,
    value: vi.fn(() => ({ cancel: vi.fn(), id: '' })),
  })
})

afterEach(() => {
  localStorage.clear()
  vi.unstubAllGlobals()
  Reflect.deleteProperty(Element.prototype, 'animate')
})

it('moves between the icon rail and the ring home without losing the page or form', async () => {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/', component: { template: '<p>概览内容</p>' } },
      { path: '/accounts', component: { template: '<input aria-label="账号搜索" />' } },
    ],
  })
  await router.push('/accounts')
  const wrapper = mount(App, {
    attachTo: document.body,
    global: { plugins: [createPinia(), router] },
  })
  await wrapper.get('[aria-label="账号搜索"]').setValue('保留搜索内容')

  const links = wrapper.findAll('nav[aria-label="主导航"] a')
  expect(links).toHaveLength(11)
  expect(wrapper.get('.rail').classes()).toContain('night')
  const current = links.filter((link) => link.attributes('aria-current') === 'page')
  expect(current.map((link) => link.text())).toEqual(['账号与额度'])
  // 未迁移的旧页面放在浅色托盘里，继续使用浅色令牌。
  expect(wrapper.get('main').classes()).toEqual(expect.arrayContaining(['legacy-sheet', 'day']))
  expect((wrapper.get('[aria-label="账号搜索"]').element as HTMLInputElement).value).toBe(
    '保留搜索内容',
  )
  expect(wrapper.find('.topbar').exists()).toBe(false)

  await wrapper.get('[aria-label="返回环形首页"]').trigger('click')
  await flushPromises()
  expect(router.currentRoute.value.path).toBe('/')
  expect(wrapper.find('.hud-home').exists()).toBe(true)
  expect(wrapper.find('.topbar').exists()).toBe(true)
  expect(wrapper.find('.rail').exists()).toBe(false)
  expect(wrapper.get('main').isVisible()).toBe(false)
  expect(wrapper.find('.hud-map').exists()).toBe(true)
  expect(wrapper.find('.hud-module.active').exists()).toBe(false)

  await wrapper.get('.hud-module[href="/"]').trigger('click')
  await flushPromises()
  expect(wrapper.find('.rail').exists()).toBe(true)
  expect(router.currentRoute.value.path).toBe('/')
  expect(wrapper.get('main').isVisible()).toBe(true)
  expect(wrapper.find('.hud-map').exists()).toBe(false)
  expect(wrapper.text()).toContain('概览内容')
  wrapper.unmount()
})

it('ignores a saved skin preference from the removed themes', async () => {
  localStorage.setItem('atelier.appearance.theme', 'millennium')
  vi.resetModules()
  const { initializeTheme } = await import('../src/app/theme')
  initializeTheme()
  expect(document.documentElement.dataset.theme).toBe('endfield')
})
