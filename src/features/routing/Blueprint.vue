<script setup lang="ts">
/* 路由蓝图：左侧 Agent 终端，中间网关中枢，右侧供应商设备，之间用传送带连接。
   货箱只随实时到达的请求出现，没有请求时画面静止；系统要求减少动效时不放货箱。 */
import { computed, onUnmounted, reactive, ref } from 'vue'
import type { EngineRoute } from '../../types/engine'
import { agentLabel, routeState } from './trace'

const props = defineProps<{
  routes: EngineRoute[]
  selected: EngineRoute | null
  connected: boolean
}>()
const emit = defineEmits<{ pick: [kind: 'agent' | 'provider', id: string] }>()

/* 按显示宽度截断：中日韩字符算两格。 */
function clip(text: string, units: number) {
  let used = 0
  let out = ''
  for (const char of text) {
    used += /[\u2e80-\uffff]/.test(char) ? 2 : 1
    if (used > units) return out + '…'
    out += char
  }
  return out
}
const W = 1000
const ROW = 74
const agents = computed(() => [...new Set(props.routes.map((r) => r.agent || '未知'))].slice(0, 5))
const providers = computed(() => {
  const names = new Map<string, string>()
  for (const route of props.routes)
    for (const step of [...(route.order ?? []), ...(route.tries ?? [])]) {
      const id = 'provider' in step ? step.provider : step.id
      if (!names.has(id)) names.set(id, 'name' in step ? step.name : id)
    }
  return [...names].slice(0, 6).map(([id, name]) => ({ id, name }))
})
const H = computed(() =>
  Math.max(300, 96 + ROW * Math.max(agents.value.length, providers.value.length, 2)),
)
const hub = computed(() => ({ x: W / 2, y: H.value / 2 }))
const rowY = (index: number, count: number) => H.value / 2 + (index - (count - 1) / 2) * ROW

/* 正交折线 + 圆角，转角半径受上下落差约束。 */
function belt(x1: number, y1: number, mid: number, x2: number, y2: number) {
  const dy = y2 - y1
  if (Math.abs(dy) < 1) return `M${x1} ${y1}H${x2}`
  const r = Math.min(20, Math.abs(dy) / 2)
  const s = Math.sign(dy)
  return `M${x1} ${y1}H${mid - r}Q${mid} ${y1} ${mid} ${y1 + s * r}V${y2 - s * r}Q${mid} ${y2} ${mid + r} ${y2}H${x2}`
}
function chevrons(x1: number, y1: number, mid: number, x2: number, y2: number) {
  const marks: string[] = []
  const run = (from: number, to: number, y: number) => {
    for (let x = from + 16; x < to - 12; x += 34)
      marks.push(`M${x - 4} ${y - 4}L${x + 2} ${y}L${x - 4} ${y + 4}Z`)
  }
  run(x1, mid - 20, y1)
  run(mid + 20, x2, y2)
  return marks.join('')
}
const inbound = computed(() =>
  agents.value.map((name, index) => {
    const y = rowY(index, agents.value.length)
    return {
      name,
      y,
      d: belt(206, y, 330, hub.value.x - 58, hub.value.y),
      marks: chevrons(206, y, 330, hub.value.x - 58, hub.value.y),
    }
  }),
)
const outbound = computed(() =>
  providers.value.map((provider, index) => {
    const y = rowY(index, providers.value.length)
    return {
      ...provider,
      y,
      d: belt(hub.value.x + 58, hub.value.y, 670, 794, y),
      marks: chevrons(hub.value.x + 58, hub.value.y, 670, 794, y),
    }
  }),
)

function lamp(kind: 'agent' | 'provider', id: string) {
  const last = props.routes.find((route) =>
    kind === 'agent' ? (route.agent || '未知') === id : route.tries?.some((t) => t.id === id),
  )
  if (!last) return 'idle'
  if (kind === 'agent') return routeState(last)
  const step = [...(last.tries ?? [])].reverse().find((t) => t.id === id)!
  if (!step.done) return 'flight'
  return (step.status ?? 0) >= 400 ? 'failed' : 'ok'
}
const active = computed(() => {
  const route = props.selected
  if (!route) return { agent: '', providers: new Set<string>() }
  return { agent: route.agent || '未知', providers: new Set((route.tries ?? []).map((t) => t.id)) }
})
const lanes = computed(() => [
  ...inbound.value.map((lane) => ({
    key: `a:${lane.name}`,
    d: lane.d,
    marks: lane.marks,
    on: active.value.agent === lane.name,
  })),
  ...outbound.value.map((lane) => ({
    key: `p:${lane.id}`,
    d: lane.d,
    marks: lane.marks,
    on: active.value.providers.has(lane.id),
  })),
])
const inFlight = computed(() => props.routes.filter((route) => !route.done).length)

/* 货箱 */
const paths = new Map<string, SVGPathElement>()
const pathRef = (key: string) => (el: unknown) => {
  if (el) paths.set(key, el as SVGPathElement)
  else paths.delete(key)
}
interface Crate {
  id: number
  x: number
  y: number
  tone: 'go' | 'ok' | 'failed'
  fade: number
}
const crates = reactive<Crate[]>([])
const quiet = ref(window.matchMedia?.('(prefers-reduced-motion: reduce)').matches ?? false)
let frame = 0
let serial = 0
const jobs: {
  crate: Crate
  legs: { key: string; ms: number }[]
  leg: number
  t0: number
  end: Crate['tone']
}[] = []

function tick(now: number) {
  for (const job of [...jobs]) {
    const leg = job.legs[job.leg]
    const path = leg && paths.get(leg.key)
    if (!leg || !path) {
      job.crate.tone = job.end
      job.crate.fade -= 0.04
      if (job.crate.fade <= 0) {
        jobs.splice(jobs.indexOf(job), 1)
        crates.splice(crates.indexOf(job.crate), 1)
      }
      continue
    }
    const progress = Math.min(1, (now - job.t0) / leg.ms)
    const point = path.getPointAtLength(path.getTotalLength() * progress)
    job.crate.x = point.x
    job.crate.y = point.y
    if (progress >= 1) {
      job.leg++
      job.t0 = now
    }
  }
  frame = jobs.length ? requestAnimationFrame(tick) : 0
}
function launch(route: EngineRoute) {
  if (quiet.value) return
  const tries = route.tries ?? []
  const legs = [{ key: `a:${route.agent || '未知'}`, ms: 650 }]
  tries.forEach((step, index) => {
    if (index) legs.push({ key: 'hub', ms: 120 })
    legs.push({ key: `p:${step.id}`, ms: 750 })
  })
  const crate = reactive<Crate>({ id: ++serial, x: -40, y: -40, tone: 'go', fade: 1 })
  crates.push(crate)
  const failed = (tries.at(-1)?.status ?? 0) >= 400
  jobs.push({ crate, legs, leg: 0, t0: performance.now(), end: failed ? 'failed' : 'ok' })
  if (!frame) frame = requestAnimationFrame(tick)
}
onUnmounted(() => cancelAnimationFrame(frame))
defineExpose({ launch })
</script>

<template>
  <div class="blueprint" :class="{ offline: !connected }">
    <svg
      :viewBox="`0 0 ${W} ${H}`"
      role="img"
      aria-label="路由蓝图：Agent、网关与供应商之间的请求通道"
    >
      <defs>
        <pattern id="bp-grid" width="20" height="20" patternUnits="userSpaceOnUse">
          <path d="M20 0H0V20" fill="none" class="grid-fine" />
        </pattern>
        <pattern id="bp-grid-major" width="100" height="100" patternUnits="userSpaceOnUse">
          <rect width="100" height="100" fill="url(#bp-grid)" />
          <path d="M100 0H0V100" fill="none" class="grid-major" />
        </pattern>
      </defs>
      <rect :width="W" :height="H" fill="url(#bp-grid-major)" />
      <text x="16" y="24" class="tag">BLUEPRINT / LIVE ROUTING</text>
      <text :x="W - 16" y="24" class="tag end">
        {{ connected ? '实时' : '连接中断 · 显示上次记录' }}
      </text>

      <!-- 传送带：边轨、带面、方向箭头三层 -->
      <g v-for="lane in lanes" :key="lane.key" class="belt" :class="{ on: lane.on }">
        <path :d="lane.d" class="rail" />
        <path :ref="pathRef(lane.key)" :d="lane.d" class="deck" />
        <path :d="lane.marks" class="mark" />
      </g>
      <path :ref="pathRef('hub')" :d="`M${hub.x} ${hub.y}h0.1`" class="hidden" />

      <!-- Agent 终端 -->
      <g
        v-for="lane in inbound"
        :key="lane.name"
        class="device"
        :class="[lamp('agent', lane.name), { on: active.agent === lane.name }]"
        role="button"
        tabindex="0"
        :aria-label="`只看 ${agentLabel(lane.name)} 的请求`"
        @click="emit('pick', 'agent', lane.name)"
        @keydown.enter="emit('pick', 'agent', lane.name)"
      >
        <rect x="60" :y="lane.y - 26" width="146" height="52" class="casing" />
        <rect x="70" :y="lane.y - 18" width="126" height="36" class="panel" />
        <path
          v-for="k in 3"
          :key="`l${k}`"
          :d="`M60 ${lane.y - 18 + k * 9}l6 -3v6z`"
          class="slot"
        />
        <path
          v-for="k in 3"
          :key="`r${k}`"
          :d="`M200 ${lane.y - 18 + k * 9}l6 -3v6z`"
          class="slot"
        />
        <circle cx="186" :cy="lane.y - 8" r="3.5" class="lamp" />
        <text x="80" :y="lane.y + 5" class="label">{{ clip(agentLabel(lane.name), 15) }}</text>
      </g>
      <text v-if="!inbound.length" x="133" :y="hub.y + 4" class="hint middle">等待第一条请求</text>

      <!-- 网关中枢 -->
      <g class="hub" :class="{ busy: inFlight > 0 }">
        <circle :cx="hub.x" :cy="hub.y" r="58" class="outer" />
        <circle :cx="hub.x" :cy="hub.y" r="48" class="ticks" />
        <circle :cx="hub.x" :cy="hub.y" r="34" class="core" />
        <text :x="hub.x" :y="hub.y - 4" class="hub-num middle">{{ inFlight }}</text>
        <text :x="hub.x" :y="hub.y + 14" class="hub-tag middle">在途请求</text>
        <text :x="hub.x" :y="hub.y + 82" class="tag middle">GATEWAY HUB</text>
      </g>

      <!-- 供应商设备 -->
      <g
        v-for="lane in outbound"
        :key="lane.id"
        class="device"
        :class="[lamp('provider', lane.id), { on: active.providers.has(lane.id) }]"
        role="button"
        tabindex="0"
        :aria-label="`只看经过 ${lane.name} 的请求`"
        @click="emit('pick', 'provider', lane.id)"
        @keydown.enter="emit('pick', 'provider', lane.id)"
      >
        <rect x="794" :y="lane.y - 26" width="146" height="52" class="casing" />
        <rect x="804" :y="lane.y - 18" width="96" height="36" class="panel" />
        <path v-for="k in 4" :key="k" :d="`M${904 + k * 6} ${lane.y - 16}v32`" class="vent" />
        <circle cx="890" :cy="lane.y - 8" r="3.5" class="lamp" />
        <text x="814" :y="lane.y + 5" class="label">{{ clip(lane.name, 10) }}</text>
      </g>
      <text v-if="!outbound.length" x="867" :y="hub.y + 4" class="hint middle">尚无上游</text>

      <!-- 货箱 -->
      <g
        v-for="crate in crates"
        :key="crate.id"
        class="crate"
        :class="crate.tone"
        :opacity="crate.fade"
        :transform="`translate(${crate.x} ${crate.y})`"
      >
        <path d="M-7 -3l7 -4l7 4v8l-7 4l-7 -4z" class="box" />
        <path d="M-7 -3l7 4l7 -4M0 1v8" class="edge" />
      </g>
    </svg>
  </div>
</template>

<style scoped>
.blueprint {
  min-width: 0;
  background: var(--screen);
}
svg {
  display: block;
  width: 100%;
  height: auto;
  font-family: var(--font-data);
}
.grid-fine {
  stroke: #e8ebe10a;
  stroke-width: 1;
}
.grid-major {
  stroke: #e8ebe116;
  stroke-width: 1;
}
.tag {
  fill: var(--faint);
  font-size: 11px;
  letter-spacing: 0.14em;
}
.end {
  text-anchor: end;
}
.middle {
  text-anchor: middle;
}
.hint {
  fill: var(--faint);
  font-size: 12px;
}
.hidden {
  stroke: none;
}
.belt path {
  fill: none;
}
.rail {
  stroke: #3a423b;
  stroke-width: 16;
}
.deck {
  stroke: #232823;
  stroke-width: 11;
}
.mark {
  fill: #fffa0040;
  stroke: none;
}
.belt.on .rail {
  stroke: #6b6a1e;
}
.belt.on .mark {
  fill: var(--signal);
}
.casing {
  fill: var(--surface);
  stroke: var(--rule);
  stroke-width: 1.5;
}
.panel {
  fill: var(--inset);
  stroke: var(--hairline);
}
.slot {
  fill: var(--rule);
}
.vent {
  stroke: var(--rule);
  stroke-width: 2;
}
.label {
  fill: var(--ink);
  font-size: 12px;
}
.lamp {
  fill: var(--rule);
}
.device {
  cursor: pointer;
  outline: none;
}
.device:hover .casing,
.device:focus-visible .casing {
  stroke: var(--muted);
}
.device.on .casing {
  stroke: var(--signal);
}
.device.ok .lamp {
  fill: var(--positive);
}
.device.flight .lamp {
  fill: var(--signal);
}
.device.failed .lamp {
  fill: var(--negative);
}
.hub .outer {
  fill: var(--surface);
  stroke: var(--rule);
  stroke-width: 2;
}
.hub .ticks {
  fill: none;
  stroke: var(--hairline);
  stroke-width: 6;
  stroke-dasharray: 2 6;
}
.hub .core {
  fill: var(--inset);
  stroke: var(--signal);
  stroke-width: 1.5;
}
.hub.busy .ticks {
  stroke: #fffa0055;
}
.hub-num {
  fill: var(--signal);
  font-size: 22px;
  font-weight: 600;
}
.hub-tag {
  fill: var(--muted);
  font-size: 9px;
}
.crate .box {
  fill: var(--signal);
  stroke: #0e110e;
  stroke-width: 1;
}
.crate .edge {
  fill: none;
  stroke: #0e110e;
  stroke-width: 1;
}
.crate.ok .box {
  fill: var(--positive);
}
.crate.failed .box {
  fill: var(--negative);
}
.offline .belt .mark,
.offline .lamp {
  fill: var(--rule);
}
</style>
