<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, reactive, ref, watch } from 'vue'
import {
  cellsAt,
  CORNERS,
  keyOf,
  LOOSE,
  outline,
  PIECES,
  SIZE,
  sizeAt,
  survey,
  type Cell,
  type Piece,
  type Placement,
} from './circuit'

/* 电路拼板。检测时横竖两道光带扫过整板；修复时坏掉的元件弹出到右侧料槽，
   然后不断拿起、旋转、试放：撞格就亮红退回，放得下但后面拼不下去也整批退回重来。
   试放只说明「正在作业」，不代表进度；只有 locked 增加（后端确认一步）才有一块锁回原位。
   纯装饰，对辅助技术隐藏，进度由外层的 progressbar 与状态文字提供。 */

const props = defineProps<{
  mode: 'scan' | 'repair'
  locked?: number
  outcome?: 'running' | 'done' | 'failed'
}>()

const CELL = 36
const ORIGIN = 30
const TRAY_X = ORIGIN + SIZE * CELL + 18
const TRAY_WIDTH = 50
const SLOT = (SIZE * CELL) / LOOSE.length
const TRAY_SCALE = 0.28

type State = 'home' | 'fault' | 'tray' | 'held' | 'clash' | 'rest' | 'locked'
interface Token {
  piece: Piece
  at: Placement
  x: number
  y: number
  angle: number
  scale: number
  ms: number
  state: State
}

const quiet = window.matchMedia?.('(prefers-reduced-motion: reduce)').matches ?? false

const center = (piece: Piece, at: Placement) => {
  const { width, height } = sizeAt(piece, at.turns)
  return { x: ORIGIN + (at.col + width / 2) * CELL, y: ORIGIN + (at.row + height / 2) * CELL }
}

const tokens = reactive<Token[]>(
  PIECES.map((piece) => ({
    piece,
    at: piece.home,
    ...center(piece, piece.home),
    angle: 0,
    scale: 1,
    ms: 0,
    state: 'home',
  })),
)
const clash = ref<Cell[]>([])
const placed = ref(0)
const phase = ref<'running' | 'done' | 'failed'>('running')
const sweep = ref(0)

/* 动作编排 -------------------------------------------------------------- */

let alive = true
let timer: ReturnType<typeof setTimeout> | undefined
let wake: (() => void) | undefined

/* 等待会被新的进度打断，这样步骤一确认就能立刻收起试放、锁定元件。 */
const pause = (ms: number) =>
  new Promise<void>((resolve) => {
    wake = resolve
    timer = setTimeout(resolve, ms)
  })
const target = () => Math.min(props.locked ?? 0, LOOSE.length)
const interrupted = () => !alive || target() > placed.value || props.outcome !== 'running'

const any = <T,>(list: readonly T[]) => list[Math.floor(Math.random() * list.length)]

function moveTo(token: Token, at: Placement, ms: number, state: State, scale = 1) {
  // 选离当前角度最近的等价角，元件不会为了转 90° 绕大半圈。
  const turn = (((at.turns * 90 - token.angle + 180) % 360) + 360) % 360
  Object.assign(token, center(token.piece, at), {
    at,
    angle: token.angle + turn - 180,
    ms,
    state,
    scale,
  })
}

function toTray(token: Token, ms: number) {
  const { piece } = token
  const angle = piece.height > piece.width ? 90 : 0
  const turn = (((angle - token.angle + 180) % 360) + 360) % 360
  Object.assign(token, {
    x: TRAY_X + TRAY_WIDTH / 2,
    y: ORIGIN + (LOOSE.indexOf(piece.id) + 0.5) * SLOT,
    angle: token.angle + turn - 180,
    scale: TRAY_SCALE,
    ms,
    state: 'tray',
  })
}

const taken = () => {
  const keys = new Set(CORNERS.map(([r, c]) => keyOf(r, c)))
  for (const token of tokens) {
    if (!['home', 'rest', 'locked'].includes(token.state)) continue
    for (const [r, c] of cellsAt(token.piece, token.at)) keys.add(keyOf(r, c))
  }
  return keys
}
const inState = (state: State) => tokens.filter((token) => token.state === state)

async function eject() {
  const loose = LOOSE.map((id) => tokens[id])
  for (const token of loose) token.state = 'fault'
  await pause(560)
  for (const token of loose) {
    toTray(token, 320)
    await pause(45)
  }
  await pause(280)
}

/* 试放一轮：同一块先撞两三次，再决定放下还是退回。 */
let last: Token | undefined
async function attempt() {
  const waiting = inState('tray')
  if (!waiting.length) return recall()
  const token = any(waiting.length > 1 ? waiting.filter((t) => t !== last) : waiting)
  last = token
  const { fits, misses } = survey(token.piece, taken())
  for (let round = 2 + Math.floor(Math.random() * 2); round > 0; round--) {
    // 从手边几种摆法里挑：看起来是在挪一格、转一下，而不是满板乱飞。
    const near = [...misses]
      .filter((m) => token.state === 'tray' || travel(token, m) > 1)
      .sort((a, b) => travel(token, a) - travel(token, b))
      .slice(0, token.state === 'tray' ? undefined : 5)
    const trial = any(near.length ? near : misses)
    moveTo(token, trial, token.state === 'tray' ? 230 : 150, 'held', 1.04)
    await pause(token.ms + 20)
    if (interrupted()) return
    token.state = 'clash'
    clash.value = trial.clash
    await pause(130)
    clash.value = []
    if (interrupted()) return
  }
  const rest = inState('rest')
  if (fits.length && rest.length < 2) {
    const near = [...fits].sort((a, b) => travel(token, a) - travel(token, b)).slice(0, 4)
    moveTo(token, any(near), 160, 'held', 1.04)
    await pause(170)
    if (interrupted()) return
    Object.assign(token, { state: 'rest', scale: 1, ms: 90 })
    await pause(150)
    return
  }
  toTray(token, 240)
  if (rest.length) await recall()
  else await pause(110)
}

/* 有一块放不进去，说明前面摆错了：试放的整批退回重来。 */
async function recall() {
  const rest = inState('rest')
  clash.value = rest.flatMap((t) => cellsAt(t.piece, t.at))
  await pause(240)
  clash.value = []
  for (const t of rest) toTray(t, 240)
  await pause(200)
}

function travel(token: Token, at: Placement) {
  const { x, y } = center(token.piece, at)
  return Math.hypot(x - token.x, y - token.y) + (at.turns !== token.at.turns ? CELL / 2 : 0)
}

async function lockNext() {
  const behind = target() - placed.value
  const token = tokens[LOOSE[placed.value]]
  clash.value = []
  for (const t of tokens) {
    if (t !== token && ['held', 'clash', 'rest'].includes(t.state)) toTray(t, 200)
  }
  moveTo(token, token.piece.home, behind > 1 ? 190 : 280, 'held', 1.06)
  await hold(token.ms)
  if (!alive) return
  Object.assign(token, { state: 'locked', scale: 1, ms: 90 })
  placed.value++
  await hold(behind > 1 ? 80 : 160)
}

/* 落位后的停顿不受打断，否则连续确认几步时元件会叠着飞。 */
const hold = (ms: number) => new Promise<void>((resolve) => (timer = setTimeout(resolve, ms)))

async function run() {
  if (quiet) return settle()
  await eject()
  while (alive) {
    if (target() > placed.value) await lockNext()
    else if (props.outcome === 'done') return void (phase.value = 'done')
    else if (props.outcome === 'failed') return halt()
    else await attempt()
  }
}

function halt() {
  clash.value = []
  for (const token of tokens) {
    if (['held', 'clash', 'rest'].includes(token.state)) toTray(token, 260)
  }
  phase.value = 'failed'
}

/* 减少动效：不试放、不飞行，只按已确认的步骤显示结果。 */
function settle() {
  LOOSE.forEach((id, index) => {
    if (index < target()) moveTo(tokens[id], PIECES[id].home, 0, 'locked')
    else toTray(tokens[id], 0)
  })
  placed.value = target()
  phase.value = props.outcome ?? 'running'
}

watch(
  () => [props.locked, props.outcome],
  () => {
    if (props.mode !== 'repair') return
    if (quiet) settle()
    else wake?.()
  },
)

onMounted(() => {
  if (props.mode === 'repair') void run()
  else if (!quiet) beat()
})
onBeforeUnmount(() => {
  alive = false
  clearTimeout(timer)
})

/* 检测光带：横竖各一道，相差半程，每拍走一格。 */
const BEAT = 130
const LAP = SIZE + 3
function beat() {
  sweep.value++
  timer = setTimeout(beat, BEAT)
}
const band = (offset: number) => ((sweep.value + offset) % LAP) - 1
const bandRow = computed(() => band(0))
const bandCol = computed(() => band(Math.floor(LAP / 2)))
const outside = (at: number) => at < 0 || at >= SIZE || undefined
const inBand = (r: number, c: number) => r === bandRow.value || c === bandCol.value

/* 画面 ------------------------------------------------------------------ */

const shapes = PIECES.map((piece) => ({
  width: piece.width * CELL,
  height: piece.height * CELL,
  viewBox: `0 0 ${piece.width} ${piece.height}`,
  face: outline(piece.shape, 0.03),
  groove: outline(piece.shape, 0.12),
}))

function tokenStyle(token: Token) {
  const { width, height } = shapes[token.piece.id]
  return {
    width: `${width}px`,
    height: `${height}px`,
    transform: `translate(${token.x - width / 2}px, ${token.y - height / 2}px) rotate(${token.angle}deg) scale(${token.scale})`,
    transitionDuration: `${token.ms}ms`,
  }
}
const scanning = (token: Token) =>
  props.mode === 'scan' && cellsAt(token.piece, token.at).some(([r, c]) => inBand(r, c))

/* 行列指示灯：每格一盏，颜色跟着占住该格的元件走，空格暗红，冲突亮红。 */
const cells = computed(() => {
  const owner = new Map<number, string>()
  for (const token of tokens) {
    if (!['home', 'fault', 'rest', 'locked'].includes(token.state)) continue
    const lamp = token.state === 'fault' ? 'clash' : token.piece.tone
    for (const [r, c] of cellsAt(token.piece, token.at)) owner.set(keyOf(r, c), lamp)
  }
  for (const [r, c] of clash.value) owner.set(keyOf(r, c), 'clash')
  return owner
})
const corner = new Set(CORNERS.map(([r, c]) => keyOf(r, c)))
const lines = Array.from({ length: SIZE }, (_, i) => i)
const lampsOf = (line: number, axis: 'row' | 'col') =>
  lines
    .map((i) => (axis === 'row' ? ([line, i] as const) : ([i, line] as const)))
    .filter(([r, c]) => !corner.has(keyOf(r, c)))
    .map(([r, c]) => ({
      tone: cells.value.get(keyOf(r, c)) ?? 'empty',
      on: props.mode === 'repair' || (axis === 'row' ? r === bandRow.value : c === bandCol.value),
    }))
const holes = lines.flatMap((r) => lines.map((c) => [r, c] as const))
</script>

<template>
  <div
    class="mnt-board"
    :data-mode="mode"
    :data-phase="phase"
    :style="{ '--cell': `${CELL}px`, '--origin': `${ORIGIN}px`, '--tray': `${TRAY_X}px` }"
    aria-hidden="true"
  >
    <div class="mnt-board-grid">
      <i
        v-for="[r, c] in holes"
        :key="keyOf(r, c)"
        :data-cell="corner.has(keyOf(r, c)) ? 'corner' : cells.has(keyOf(r, c)) ? 'used' : 'hole'"
      />
    </div>
    <template v-for="axis in ['row', 'col'] as const" :key="axis">
      <span
        v-for="line in lines"
        :key="line"
        class="mnt-board-lamps"
        :data-axis="axis"
        :style="{ '--line': line }"
      >
        <i
          v-for="(lamp, index) in lampsOf(line, axis)"
          :key="index"
          :data-tone="lamp.tone"
          :data-on="lamp.on || undefined"
        />
      </span>
    </template>
    <div v-if="mode === 'repair'" class="mnt-board-tray">
      <i v-for="id in LOOSE" :key="id" />
    </div>
    <svg
      v-for="token in tokens"
      :key="token.piece.id"
      class="mnt-piece"
      :viewBox="shapes[token.piece.id].viewBox"
      :data-tone="token.piece.tone"
      :data-state="token.state"
      :data-lit="scanning(token) || undefined"
      :style="tokenStyle(token)"
    >
      <g>
        <path class="mnt-piece-face" :d="shapes[token.piece.id].face" />
        <rect
          v-for="[r, c] in token.piece.shape"
          :key="`${r}${c}`"
          class="mnt-piece-chip"
          :x="c + 0.29"
          :y="r + 0.29"
          width="0.42"
          height="0.42"
        />
        <path class="mnt-piece-groove" :d="shapes[token.piece.id].groove" />
        <path class="mnt-piece-edge" :d="shapes[token.piece.id].face" />
      </g>
    </svg>
    <i
      v-for="[r, c] in clash"
      :key="`x${keyOf(r, c)}`"
      class="mnt-board-clash"
      :style="{ '--r': r, '--c': c }"
    />
    <template v-if="mode === 'scan'">
      <i
        class="mnt-board-band"
        data-axis="row"
        :data-off="outside(bandRow)"
        :style="{ '--at': bandRow }"
      />
      <i
        class="mnt-board-band"
        data-axis="col"
        :data-off="outside(bandCol)"
        :style="{ '--at': bandCol }"
      />
    </template>
    <template v-if="phase === 'done'">
      <i class="mnt-board-burst" />
      <span class="mnt-board-stamp"><b>修复完成</b></span>
    </template>
  </div>
</template>
