import { describe, it, expect, beforeEach } from 'vitest'
import { mount, flushPromises } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import App from '../src/App.vue'
import { router as appRouter } from '../src/app/router'
const settle = async () => {
  await new Promise((r) => setTimeout(r, 320))
  await flushPromises()
}
beforeEach(() => {
  setActivePinia(createPinia())
  HTMLDialogElement.prototype.showModal = function () {
    this.setAttribute('open', '')
  }
})
describe('app shell', () => {
  it('keeps the settings sheet to appearance only, without a demo switch', async () => {
    await appRouter.push('/')
    const wrapper = mount(App, { global: { plugins: [appRouter] } })
    await settle()
    await wrapper.get('[aria-label="应用设置"]').trigger('click')
    const sheet = wrapper.get('dialog')
    expect(sheet.text()).not.toContain('演示交互')
    expect(sheet.find('[role=switch]').exists()).toBe(false)
    expect(sheet.text()).toContain('Codex Atelier · v0.1.0')
    wrapper.unmount()
  })
  it('drops the demo-only sidebar entries and keeps the real ones', async () => {
    await appRouter.push('/accounts')
    const wrapper = mount(App, { global: { plugins: [appRouter] } })
    await settle()
    const labels = wrapper.findAll('nav[aria-label="主导航"] a .rail-label').map((a) => a.text())
    expect(labels).toHaveLength(11)
    for (const removed of ['扩展管理', '诊断与回滚', '人设与陪伴'])
      expect(labels).not.toContain(removed)
    for (const kept of ['账号与额度', '模型与连接', '行为插件', '线程管理', '维护工具'])
      expect(labels).toContain(kept)
    expect(wrapper.text()).not.toContain('DEMO ADAPTER')
    expect(wrapper.text()).not.toContain('LOCAL ADAPTER')
    expect(wrapper.text()).not.toContain('受限本机管理')
    wrapper.unmount()
  })
})
