import { mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import CircuitBoard from '../src/features/maintenance/CircuitBoard.vue'
import {
  cellsAt,
  CORNERS,
  keyOf,
  lockedPieces,
  LOOSE,
  outline,
  PIECES,
  SIZE,
  survey,
} from '../src/features/maintenance/circuit'

const corners = CORNERS.map(([r, c]) => keyOf(r, c))

describe('circuit board layout', () => {
  it('fills every usable cell exactly once', () => {
    const keys = PIECES.flatMap((p) => cellsAt(p, p.home).map(([r, c]) => keyOf(r, c)))
    expect(new Set(keys).size).toBe(keys.length)
    expect([...keys, ...corners].sort((a, b) => a - b)).toEqual(
      Array.from({ length: SIZE * SIZE }, (_, i) => i),
    )
  })

  it('separates real fits from collisions and never offers the solved position', () => {
    const fixed = PIECES.filter((p) => !LOOSE.includes(p.id))
    const taken = new Set([
      ...corners,
      ...fixed.flatMap((p) => cellsAt(p, p.home).map(([r, c]) => keyOf(r, c))),
    ])
    for (const id of LOOSE) {
      const { fits, misses } = survey(PIECES[id], taken)
      expect(misses.length).toBeGreaterThan(0)
      expect(misses.every((m) => m.clash.length > 0)).toBe(true)
      for (const fit of fits) {
        expect(cellsAt(PIECES[id], fit).some(([r, c]) => taken.has(keyOf(r, c)))).toBe(false)
        expect(fit).not.toMatchObject(PIECES[id].home)
      }
    }
  })

  it('traces a closed outline and maps steps to locked pieces', () => {
    expect(outline([[0, 0]], 0.1)).toBe('M0.1 0.1L0.9 0.1L0.9 0.9L0.1 0.9Z')
    expect([0, 1, 2, 3, 4, 5].map((n) => lockedPieces(n, 5))).toEqual([0, 1, 2, 3, 4, 5])
    expect([0, 1, 2, 3].map((n) => lockedPieces(n, 3))).toEqual([0, 1, 3, 5])
  })
})

describe('CircuitBoard', () => {
  beforeEach(() => void vi.useFakeTimers())
  afterEach(() => void vi.useRealTimers())
  const repair = () =>
    mount(CircuitBoard, { props: { mode: 'repair', locked: 0, outcome: 'running' } })
  const count = (wrapper: ReturnType<typeof repair>, state: string) =>
    wrapper.findAll(`.mnt-piece[data-state="${state}"]`).length

  it('keeps trying without ever locking a piece before a step is confirmed', async () => {
    const wrapper = repair()
    const seen = new Set<string>()
    for (let i = 0; i < 300; i++) {
      await vi.advanceTimersByTimeAsync(60)
      for (const piece of wrapper.findAll('.mnt-piece')) seen.add(piece.attributes('data-state')!)
      expect(count(wrapper, 'locked')).toBe(0)
    }
    expect([...seen]).toEqual(expect.arrayContaining(['fault', 'tray', 'held', 'clash', 'rest']))
    await wrapper.setProps({ locked: 2 })
    await vi.advanceTimersByTimeAsync(1500)
    expect(count(wrapper, 'locked')).toBe(2)
    wrapper.unmount()
    expect(vi.getTimerCount()).toBe(0)
  })

  it('stamps completion only after every piece is back', async () => {
    const wrapper = repair()
    await vi.advanceTimersByTimeAsync(2000)
    await wrapper.setProps({ locked: 5, outcome: 'done' })
    expect(wrapper.text()).toBe('')
    await vi.advanceTimersByTimeAsync(2400)
    expect(count(wrapper, 'locked')).toBe(5)
    expect(wrapper.text()).toBe('修复完成')
    wrapper.unmount()
  })

  it('stops and leaves the holes open when the repair fails', async () => {
    const wrapper = repair()
    await vi.advanceTimersByTimeAsync(2500)
    await wrapper.setProps({ locked: 1, outcome: 'failed' })
    await vi.advanceTimersByTimeAsync(2000)
    expect(wrapper.attributes('data-phase')).toBe('failed')
    expect([count(wrapper, 'locked'), count(wrapper, 'tray')]).toEqual([1, 4])
    expect(wrapper.text()).toBe('')
    expect(vi.getTimerCount()).toBe(0)
    wrapper.unmount()
  })
})
