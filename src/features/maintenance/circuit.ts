/* 修复面板上的电路拼板：6×6 的板子，四角不可用，其余 32 格由 8 块四格元件拼满。
   三块始终在板上，五块在修复开始时弹出，随后端确认的步骤逐块锁回原位。
   这里只有几何和「哪里放得下、哪里会撞」的判断，动作编排在 CircuitBoard.vue。 */

export const SIZE = 6

export type Cell = readonly [row: number, col: number]
export interface Placement {
  row: number
  col: number
  /** 顺时针转了几个 90°。 */
  turns: number
}
export interface Piece {
  id: number
  tone: 'lime' | 'blue'
  shape: readonly Cell[]
  width: number
  height: number
  home: Placement
}

// prettier-ignore
const LAYOUT: readonly (readonly Cell[])[] = [
  [[0, 1], [1, 0], [1, 1], [2, 0]],
  [[0, 2], [0, 3], [0, 4], [1, 3]],
  [[1, 2], [2, 1], [2, 2], [2, 3]],
  [[1, 4], [2, 4], [3, 3], [3, 4]],
  [[1, 5], [2, 5], [3, 5], [4, 5]],
  [[3, 0], [4, 0], [4, 1], [5, 1]],
  [[3, 1], [3, 2], [4, 2], [5, 2]],
  [[4, 3], [4, 4], [5, 3], [5, 4]],
]

const span = (values: number[]) => Math.max(...values) - Math.min(...values) + 1

export const PIECES: readonly Piece[] = LAYOUT.map((cells, id) => {
  const rows = cells.map(([r]) => r)
  const cols = cells.map(([, c]) => c)
  const row = Math.min(...rows)
  const col = Math.min(...cols)
  return {
    id,
    tone: id % 2 ? 'lime' : 'blue',
    shape: cells.map(([r, c]) => [r - row, c - col] as const),
    width: span(cols),
    height: span(rows),
    home: { row, col, turns: 0 },
  }
})

/** 弹出并逐步修回的元件，按锁定顺序排列。 */
export const LOOSE: readonly number[] = [1, 4, 3, 6, 2]
export const CORNERS: readonly Cell[] = [
  [0, 0],
  [0, SIZE - 1],
  [SIZE - 1, 0],
  [SIZE - 1, SIZE - 1],
]

export const keyOf = (row: number, col: number) => row * SIZE + col

/** 已确认的步骤对应锁定几块：步骤数不是五时按比例分配，全部完成才锁满。 */
export function lockedPieces(doneSteps: number, totalSteps: number) {
  return Math.floor((doneSteps * LOOSE.length) / totalSteps)
}

export function sizeAt(piece: Piece, turns: number) {
  return turns % 2
    ? { width: piece.height, height: piece.width }
    : { width: piece.width, height: piece.height }
}

export function cellsAt(piece: Piece, at: Placement): Cell[] {
  let cells = piece.shape
  let height = piece.height
  let width = piece.width
  for (let i = 0; i < at.turns; i++) {
    const rows = height
    cells = cells.map(([r, c]) => [c, rows - 1 - r] as const)
    ;[height, width] = [width, height]
  }
  return cells.map(([r, c]) => [r + at.row, c + at.col] as const)
}

export interface Trial extends Placement {
  /** 与已占用格或四角冲突的格子；为空表示放得下。 */
  clash: Cell[]
}

/* 列出一块元件在板内的所有摆法，按「放得下」和「差一点」分开。
   差一点指撞一到两格；一块都没有时退而取冲突最少的。原位不算，那是留给确认时用的。 */
export function survey(piece: Piece, taken: ReadonlySet<number>) {
  const fits: Trial[] = []
  const bumps: Trial[] = []
  for (let turns = 0; turns < 4; turns++) {
    const { width, height } = sizeAt(piece, turns)
    for (let row = 0; row <= SIZE - height; row++) {
      for (let col = 0; col <= SIZE - width; col++) {
        const at = { row, col, turns }
        const clash = cellsAt(piece, at).filter(([r, c]) => taken.has(keyOf(r, c)))
        if (clash.length) bumps.push({ ...at, clash })
        else if (row !== piece.home.row || col !== piece.home.col || turns)
          fits.push({ ...at, clash })
      }
    }
  }
  const least = Math.min(...bumps.map((b) => b.clash.length))
  return { fits, misses: bumps.filter((b) => b.clash.length <= Math.max(2, least)) }
}

/* 沿元件外轮廓走一圈并整体向内收 inset，返回 SVG 路径；坐标单位是格。 */
export function outline(shape: readonly Cell[], inset: number) {
  const has = new Set(shape.map(([r, c]) => `${r},${c}`))
  const next = new Map<string, readonly [number, number]>()
  const edge = (x1: number, y1: number, x2: number, y2: number) => next.set(`${x1},${y1}`, [x2, y2])
  for (const [r, c] of shape) {
    if (!has.has(`${r - 1},${c}`)) edge(c, r, c + 1, r)
    if (!has.has(`${r},${c + 1}`)) edge(c + 1, r, c + 1, r + 1)
    if (!has.has(`${r + 1},${c}`)) edge(c + 1, r + 1, c, r + 1)
    if (!has.has(`${r},${c - 1}`)) edge(c, r + 1, c, r)
  }
  const first = [...next.keys()][0].split(',').map(Number) as [number, number]
  const points: [number, number][] = [first]
  let at: readonly [number, number] = next.get(first.join(','))!
  while (at[0] !== first[0] || at[1] !== first[1]) {
    points.push([at[0], at[1]])
    at = next.get(at.join(','))!
  }
  const step = (a: readonly number[], b: readonly number[]) => [
    Math.sign(b[0] - a[0]),
    Math.sign(b[1] - a[1]),
  ]
  const path = points.flatMap((p, i) => {
    const [ax, ay] = step(points.at(i - 1)!, p)
    const [bx, by] = step(p, points[(i + 1) % points.length])
    if (ax === bx && ay === by) return []
    return `${p[0] + (-ay - by) * inset} ${p[1] + (ax + bx) * inset}`
  })
  return `M${path.join('L')}Z`
}
