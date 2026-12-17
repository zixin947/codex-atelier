import type { UsageTotals } from '../../types/engine'

export function tokens(value: number) {
  if (value >= 1e9) return `${(value / 1e9).toFixed(2)}B`
  if (value >= 1e6) return `${(value / 1e6).toFixed(2)}M`
  if (value >= 1e3) return `${(value / 1e3).toFixed(1)}K`
  return String(value)
}

export const totalTokens = (t: UsageTotals) => t.input + t.output + t.cache_read + t.cache_write

/* 缓存命中率：缓存读取占全部输入（含缓存）的比例。 */
export function cacheRate(t: UsageTotals) {
  const all = t.input + t.cache_read + t.cache_write
  return all ? t.cache_read / all : null
}

export function money(value: number, unpriced = 0) {
  if (!value && unpriced) return '—'
  return `$${value.toFixed(value >= 100 ? 0 : 2)}`
}

export const percent = (value: number | null) =>
  value === null ? '—' : `${(value * 100).toFixed(1)}%`

export function averageFirstToken(t: UsageTotals) {
  return t.timed && t.ttft_ms ? `${(t.ttft_ms / t.timed / 1000).toFixed(2)} s` : '—'
}

export const dateTime = (value: string) =>
  new Date(value).toLocaleString('zh-CN', {
    month: '2-digit',
    day: '2-digit',
    hour: '2-digit',
    minute: '2-digit',
  })

export const periods = [
  { id: 'today', label: '今天' },
  { id: '7d', label: '7 天' },
  { id: '30d', label: '30 天' },
  { id: 'all', label: '全部' },
] as const

export type Period = (typeof periods)[number]['id']
