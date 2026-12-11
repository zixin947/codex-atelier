<script setup lang="ts">
import CockpitRepair from './CockpitRepair.vue'
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { invoke, isTauri } from '@tauri-apps/api/core'
import Icon from '../../shared/components/Icon.vue'
import Modal from '../../shared/components/Modal.vue'
import { threadsService as service } from '../../services/threads'
import type { ThreadCatalog, ThreadDetail, ThreadPlan, ThreadBackup } from '../../types/threads'
import {
  compact,
  filterThreads,
  projectName,
  usageSegments,
  exportMarkdown,
  scopeThreads,
  threadKind,
} from './model'
import './threads.css'
import UsageHistory from './UsageHistory.vue'
import PageHeader from '../../shared/night/PageHeader.vue'
import Readouts, { type Readout } from '../../shared/night/Readouts.vue'
import RingGauge from '../../shared/night/RingGauge.vue'
const catalog = ref<ThreadCatalog | null>(null)
const busy = ref(false),
  error = ref(''),
  notice = ref(''),
  selected = ref(''),
  detail = ref<ThreadDetail | null>(null),
  detailBusy = ref(false),
  detailError = ref('')
const scope = ref('conversation')
const repairTarget = ref('')
const repairRange = ref('all')
const search = ref(''),
  project = ref(''),
  archive = ref('all'),
  model = ref(''),
  start = ref(''),
  end = ref(''),
  sort = ref('updated'),
  range = ref('all'),
  tab = ref('usage'),
  grouped = ref(true),
  showDetail = ref(true),
  allProjects = ref(false)
const page = ref(1),
  checked = ref<string[]>([]),
  plan = ref<ThreadPlan | null>(null),
  confirmed = ref(false),
  inspecting = ref(false),
  backupOpen = ref(false),
  backups = ref<ThreadBackup[]>([])
let detailSequence = 0
let scanGeneration = 0
const scanning = ref(false),
  scanned = ref(0)
const usageCache = ref<Record<string, ThreadDetail>>({})
const scanFailures = ref(0)
const aggregate = computed(() => {
  const details = filtered.value
    .map((r) => usageCache.value[r.id])
    .filter((d): d is ThreadDetail => !!d)
  return {
    count: details.length,
    known: details.filter((d) => d.usage !== null).length,
    bytes: details.reduce((s, d) => s + d.bytes, 0),
    input: details.reduce((s, d) => s + (d.usage?.input ?? 0), 0),
    cached: details.reduce((s, d) => s + (d.usage?.cached ?? 0), 0),
    output: details.reduce((s, d) => s + (d.usage?.output ?? 0), 0),
  }
})
function cacheRate(id: string) {
  const u = usageCache.value[id]?.usage
  return u?.input ? `${((u.cached / u.input) * 100).toFixed(1)}%` : '—'
}
async function scanUsage() {
  if (scanning.value) {
    scanGeneration++
    scanning.value = false
    return
  }
  const gen = ++scanGeneration
  scanning.value = true
  scanned.value = 0
  scanFailures.value = 0
  const ids = visible.value.map((r) => r.id)
  for (const id of ids) {
    if (gen !== scanGeneration) break
    try {
      const d = await service.detail(id)
      if (gen === scanGeneration) usageCache.value[id] = d
    } catch {
      scanFailures.value++
    } finally {
      if (gen === scanGeneration) scanned.value++
    }
  }
  if (gen === scanGeneration) scanning.value = false
}
onBeforeUnmount(() => {
  scanGeneration++
  detailSequence++
})
const rows = computed(() =>
  (catalog.value?.threads ?? []).map((r) => ({
    ...r,
    model: r.model || usageCache.value[r.id]?.models.at(-1) || '',
  })),
)
const scoped = computed(() => scopeThreads(rows.value, scope.value))
const filtered = computed(() =>
  filterThreads(scoped.value, {
    search: search.value,
    project: project.value,
    archive: archive.value,
    model: model.value,
    start: start.value,
    end: end.value,
    sort: sort.value,
  }),
)
const projects = computed(() =>
  [...new Set(scoped.value.map((r) => r.cwd))].map((path) => ({
    path,
    name: projectName(path),
    count: scoped.value.filter((r) => r.cwd === path).length,
  })),
)
const models = computed(() => [...new Set(rows.value.map((r) => r.model).filter(Boolean))])
// 项目按线程数排序，默认只显示前几个；当前选中的项目始终可见。
const projectLimit = 6
const shownProjects = computed(() => {
  const ranked = [...projects.value].sort((a, b) => b.count - a.count)
  if (allProjects.value) return ranked
  const top = ranked.slice(0, projectLimit)
  const active = ranked.find((p) => p.path === project.value)
  return active && !top.includes(active) ? [...top, active] : top
})
const kinds = computed(() => {
  const count = { conversation: 0, subtask: 0, unverified: 0 }
  for (const r of rows.value) count[threadKind(r)]++
  return count
})
const pages = computed(() => Math.max(1, Math.ceil(filtered.value.length / 40)))
const pad = (n: number) => String(n).padStart(2, '0')
const visible = computed(() => filtered.value.slice((page.value - 1) * 40, page.value * 40))
const groups = computed(() =>
  grouped.value
    ? [...new Set(visible.value.map((r) => r.cwd))].map((path) => ({
        path,
        name: projectName(path),
        rows: visible.value.filter((r) => r.cwd === path),
      }))
    : [{ path: 'all', name: '全部线程', rows: visible.value }],
)
const current = computed(() => rows.value.find((r) => r.id === selected.value))
const totals = computed(() => ({
  tokens: filtered.value.reduce((sum, r) => sum + (r.tokens ?? 0), 0),
  known: filtered.value.filter((r) => r.tokens !== null).length,
  archived: filtered.value.filter((r) => r.archived).length,
  mismatch: filtered.value.filter((r) => r.provider !== catalog.value?.provider).length,
}))
const mismatch = computed(() =>
  filtered.value.filter(
    (r) => threadKind(r) === 'conversation' && r.provider !== catalog.value?.provider,
  ),
)
const alignable = computed(() => filtered.value.filter((r) => threadKind(r) === 'conversation'))
const canAlignTargets = computed(
  () =>
    targets.value.length > 0 &&
    targets.value.every((id) =>
      rows.value.some((r) => r.id === id && threadKind(r) === 'conversation'),
    ),
)
const segments = computed(() => (detail.value?.usage ? usageSegments(detail.value.usage) : []))
const segmentLabels = ['输入（非缓存）', '缓存输入', '输出（非推理）', '推理输出']
const segmentTotal = computed(() => segments.value.reduce((a, b) => a + b, 0))
const cacheShare = computed(() =>
  detail.value?.usage?.input ? detail.value.usage.cached / detail.value.usage.input : null,
)
const sourceLabel = computed(() =>
  catalog.value?.source === 'demo'
    ? '演示数据 · 不连接本机'
    : catalog.value?.listingSource === 'official'
      ? '官方线程列表 · 本机索引补充'
      : catalog.value?.listingSource === 'index'
        ? '本机线程索引 · 跨 Provider'
        : catalog.value
          ? '原始索引 · 官方列表未确认'
          : '尚未读取',
)
const readouts = computed<Readout[]>(() => {
  const a = aggregate.value
  return [
    {
      label: 'Threads · 当前筛选',
      value: String(filtered.value.length),
      hint: `${projects.value.length} 个项目 · ${totals.value.archived} 条已归档`,
    },
    {
      label: 'Tokens · 已记录',
      value: compact(totals.value.tokens),
      hint: `${totals.value.known} / ${filtered.value.length} 条索引有记录`,
    },
    {
      label: 'Cache · 缓存命中',
      value: a.input ? `${((a.cached / a.input) * 100).toFixed(1)}%` : '—',
      hint: a.known ? `缓存 ${compact(a.cached)} / 输入 ${compact(a.input)}` : '解析记录后统计',
      tone: 'signal',
    },
    {
      label: 'Output · 输出',
      value: a.known ? compact(a.output) : '—',
      hint: '含推理 · 已解析部分',
    },
    {
      label: 'Files · 记录文件',
      value: a.count ? bytes(a.bytes) : '—',
      hint: `${a.count} / ${filtered.value.length} 条已解析`,
    },
  ]
})
const targets = computed(() =>
  checked.value.length ? checked.value : selected.value ? [selected.value] : [],
)
const providerOptions = computed(() =>
  [
    ...new Set([
      ...(catalog.value?.providerOptions ?? []),
      catalog.value?.provider ?? '',
      ...rows.value.map((r) => r.provider),
    ]),
  ]
    .filter(Boolean)
    .sort(),
)
function openAlignment(range: string) {
  repairRange.value = range
  if (!providerOptions.value.includes(repairTarget.value)) {
    repairTarget.value = catalog.value?.provider || providerOptions.value[0] || ''
  }
  inspecting.value = true
}
const date = (n: number) =>
  n
    ? new Date(n).toLocaleString('zh-CN', {
        month: '2-digit',
        day: '2-digit',
        hour: '2-digit',
        minute: '2-digit',
      })
    : '未知'
const bytes = (n: number) => `${(n / 1024 / 1024).toFixed(1)} MB`
watch([search, project, archive, model, start, end, sort, scope], () => {
  page.value = 1
  checked.value = []
  if (!filtered.value.some((r) => r.id === selected.value)) {
    selected.value = ''
    detail.value = null
    detailError.value = ''
    detailSequence++
  }
})
watch(range, () => {
  end.value = ''
  if (range.value === 'all') {
    start.value = ''
    return
  }
  if (range.value !== 'custom') {
    const d = new Date()
    if (range.value === 'week') d.setDate(d.getDate() - 6)
    start.value = `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`
  }
})
async function load() {
  busy.value = true
  error.value = ''
  try {
    scanGeneration++
    scanning.value = false
    usageCache.value = {}
    catalog.value = await service.catalog()
    checked.value = checked.value.filter((id) => scoped.value.some((r) => r.id === id))
    if (!scoped.value.some((r) => r.id === selected.value))
      selected.value = scoped.value[0]?.id ?? ''
    if (selected.value) await readDetail(selected.value)
  } catch (e) {
    error.value = String(e)
  } finally {
    busy.value = false
  }
}
async function readDetail(id: string) {
  selected.value = id
  detail.value = null
  detailError.value = ''
  detailBusy.value = true
  const seq = ++detailSequence
  try {
    const d = await service.detail(id)
    if (seq === detailSequence) {
      detail.value = d
      usageCache.value[id] = d
    }
  } catch (e) {
    if (seq === detailSequence) detailError.value = String(e)
  } finally {
    if (seq === detailSequence) detailBusy.value = false
  }
}
function choose(id: string) {
  showDetail.value = true
  void readDetail(id)
}
async function preview(
  action: 'provider' | 'migration' | 'archive',
  value: string,
  ids = targets.value,
) {
  error.value = ''
  busy.value = true
  try {
    plan.value = await service.preview(ids, action, value)
    confirmed.value = false
    inspecting.value = false
  } catch (e) {
    error.value = String(e)
  } finally {
    busy.value = false
  }
}
async function apply() {
  if (!plan.value || !confirmed.value) return
  busy.value = true
  error.value = ''
  try {
    const result = await service.apply(plan.value.ticket)
    plan.value = null
    notice.value = result
      ? `${result.localProjectRecoveryDeferred ? '项目恢复已延后，尚未全部完成；需退出相关 Desktop 后再执行。' : ''}${result.message}。${result.verificationError ? `修复后复检失败：${result.verificationError}` : result.remainingChanges === undefined ? '' : `复检剩余 ${result.remainingChanges} 项待处理`}。元数据重建失败 ${result.metadataRebuildFailedCount ?? 0} 项；跳过文件 ${result.skippedRolloutFileCount ?? 0} 项、数据库 ${result.skippedSqliteFileCount ?? 0} 项。${result.backupDirs?.length ? `备份：${result.backupDirs.join('；')}` : ''}`
      : '演示索引已更新。'
    await load()
  } catch (e) {
    error.value = String(e)
  } finally {
    busy.value = false
  }
}
async function openBackups() {
  busy.value = true
  try {
    backups.value = await service.backups()
    backupOpen.value = true
  } catch (e) {
    error.value = String(e)
  } finally {
    busy.value = false
  }
}
async function restore(id: string) {
  try {
    plan.value = await service.restore(id)
    confirmed.value = false
    backupOpen.value = false
  } catch (e) {
    error.value = String(e)
  }
}
async function download(format: 'md' | 'json') {
  if (!detail.value || !current.value) return
  if (isTauri()) {
    try {
      const path = await invoke<string>('threads_export', { id: current.value.id, format })
      notice.value = `已导出到 ${path}`
    } catch (e) {
      error.value = String(e)
    }
    return
  }
  const content =
    format === 'md'
      ? exportMarkdown(current.value.title, detail.value.messages)
      : JSON.stringify({ thread: current.value, detail: detail.value }, null, 2)
  const url = URL.createObjectURL(
    new Blob([content], {
      type: format === 'md' ? 'text/markdown;charset=utf-8' : 'application/json',
    }),
  )
  const a = document.createElement('a')
  a.href = url
  a.download = `thread-${current.value.id.replace(/[^\w-]/g, '_')}.${format}`
  a.click()
  URL.revokeObjectURL(url)
  notice.value = detail.value.complete
    ? '已导出所选会话。'
    : '已导出解析到的部分记录；完整性提示见详情。'
}
async function copy() {
  try {
    await navigator.clipboard.writeText(selected.value)
    notice.value = '线程 ID 已复制'
  } catch {
    error.value = '无法访问剪贴板'
  }
}
function togglePage(event: Event) {
  checked.value = (event.target as HTMLInputElement).checked ? visible.value.map((r) => r.id) : []
}
onMounted(() => {
  void load().then(() => {
    if (catalog.value) return scanUsage()
  })
})
</script>
<template>
  <section class="n-page threads">
    <PageHeader sector="09" path="LOCAL / THREAD ARCHIVE" title="线程管理" en="THREADS">
      <template #description
        >索引存在不代表能续聊；缺少记录文件也不等于无效，不会自动删除。<span class="n-tag source">{{
          sourceLabel
        }}</span></template
      >
      <button
        v-if="catalog?.provider && alignable.length"
        class="n-btn"
        :class="{ caution: mismatch.length }"
        :disabled="busy"
        @click="openAlignment('all')"
      >
        <Icon name="shield" :size="15" />线程对齐检查<template v-if="mismatch.length">
          · {{ mismatch.length }} 项与当前连接不同</template
        >
      </button>
      <button class="n-btn" :disabled="busy || !catalog" @click="openBackups">操作备份</button>
      <button class="n-btn" :disabled="busy" @click="load">
        <Icon name="refresh" :size="15" :class="{ spinning: busy }" />{{
          busy ? '更新中…' : '刷新'
        }}
      </button>
    </PageHeader>

    <p v-if="error" class="n-note negative" role="alert">
      <span>{{ error }}</span>
    </p>
    <p v-if="notice" class="n-note positive" role="status">
      <span>{{ notice }}</span
      ><button aria-label="关闭通知" @click="notice = ''">×</button>
    </p>
    <p v-for="w in catalog?.warnings" :key="w" class="n-note caution">
      <span>{{ w }}</span>
    </p>

    <div v-if="!catalog" class="n-panel n-empty" role="status">
      <Icon :name="busy ? 'refresh' : 'history'" :class="{ spinning: busy }" :size="32" />
      <h2>{{ busy ? '正在载入线程…' : '暂时无法载入线程' }}</h2>
      <button v-if="!busy" class="n-btn" @click="load">重试</button>
    </div>
    <template v-else>
      <Readouts :items="readouts" />

      <div class="projects" role="group" aria-label="项目筛选">
        <span class="n-label">Project</span>
        <button class="n-chip" :aria-pressed="!project" @click="project = ''">
          <span>全部</span><span class="n-num">{{ scoped.length }}</span>
        </button>
        <button
          v-for="p in shownProjects"
          :key="p.path"
          class="n-chip"
          :aria-pressed="project === p.path"
          :title="p.path"
          @click="project = p.path"
        >
          <span>{{ p.name }}</span
          ><span class="n-num">{{ p.count }}</span>
        </button>
        <button
          v-if="projects.length > projectLimit"
          class="n-btn quiet small"
          :aria-expanded="allProjects"
          @click="allProjects = !allProjects"
        >
          {{ allProjects ? '收起项目' : `+ ${projects.length - projectLimit} 个项目` }}
        </button>
      </div>

      <div class="toolbar">
        <label class="n-field search"
          ><Icon name="search" :size="15" /><input
            v-model="search"
            aria-label="搜索线程"
            placeholder="搜索线程、项目、路径或模型"
        /></label>
        <select v-model="scope" class="n-select" aria-label="线程统计范围">
          <option value="conversation">普通对话 · {{ kinds.conversation }}</option>
          <option value="subtask">子任务 · {{ kinds.subtask }}</option>
          <option value="unverified">未验证索引 · {{ kinds.unverified }}</option>
          <option value="all">全部索引 · {{ rows.length }}</option>
        </select>
        <div class="n-seg" role="group" aria-label="归档筛选">
          <button
            v-for="item in [
              { v: 'all', t: '全部' },
              { v: 'active', t: '未归档' },
              { v: 'archived', t: '已归档' },
            ]"
            :key="item.v"
            :aria-pressed="archive === item.v"
            @click="archive = item.v"
          >
            {{ item.t }}
          </button>
        </div>
        <select v-model="model" class="n-select" aria-label="模型筛选">
          <option value="">全部模型</option>
          <option v-for="m in models" :key="m">{{ m }}</option>
        </select>
        <select v-model="sort" class="n-select" aria-label="排序">
          <option value="updated">最近更新</option>
          <option value="tokens">Token 用量</option>
          <option value="title">标题</option>
        </select>
        <select v-model="range" class="n-select" aria-label="时间范围">
          <option value="all">全部时间</option>
          <option value="today">今天</option>
          <option value="week">近 7 天</option>
          <option value="custom">自定义日期</option>
        </select>
        <template v-if="range === 'custom'"
          ><input v-model="start" class="n-input" type="date" aria-label="开始日期" /><input
            v-model="end"
            class="n-input"
            type="date"
            aria-label="结束日期"
        /></template>
        <span class="toggles">
          <button
            class="n-btn icon"
            :aria-pressed="grouped"
            title="按项目分组"
            aria-label="项目分组"
            @click="grouped = !grouped"
          >
            <Icon name="box" :size="16" /></button
          ><button
            class="n-btn icon"
            :aria-pressed="showDetail"
            title="详情面板"
            aria-label="详情面板"
            @click="showDetail = !showDetail"
          >
            <Icon name="book" :size="16" />
          </button>
        </span>
      </div>

      <div class="workspace" :class="{ 'with-detail': showDetail }">
        <section class="n-panel list" aria-label="线程列表">
          <div class="list-actions">
            <span class="count">{{
              checked.length ? `已选 ${checked.length} 条` : `${filtered.length} 条结果`
            }}</span
            ><button
              class="n-link"
              :disabled="!targets.length || busy"
              @click="preview('archive', 'true')"
            >
              归档</button
            ><button
              class="n-link"
              :disabled="!targets.length || busy"
              @click="preview('archive', 'false')"
            >
              取消归档</button
            ><button class="n-link" @click="scanUsage">
              {{ scanning ? `停止解析 ${scanned}/${visible.length}` : '解析本页用量' }}</button
            ><button
              class="n-btn primary thread-sync-button"
              :disabled="
                (checked.length ? !canAlignTargets : !alignable.length) || !catalog.provider || busy
              "
              :title="checked.length ? `同步勾选的 ${checked.length} 条主对话` : '同步全部主对话'"
              @click="openAlignment(checked.length ? 'selected' : 'all')"
            >
              同步线程
            </button>
            <span v-if="scanFailures" class="failures">{{ scanFailures }} 条解析失败</span>
          </div>
          <div class="table-scroll">
            <table class="n-table">
              <colgroup>
                <col class="col-check" />
                <col />
                <col class="col-number" />
                <col class="col-number" />
                <col class="col-time" />
              </colgroup>
              <thead>
                <tr>
                  <th scope="col">
                    <input
                      type="checkbox"
                      aria-label="选择当前页全部线程"
                      :checked="visible.length > 0 && visible.every((r) => checked.includes(r.id))"
                      @change="togglePage"
                    />
                  </th>
                  <th scope="col">线程</th>
                  <th scope="col" class="end">Token</th>
                  <th scope="col" class="end">缓存</th>
                  <th scope="col" class="end">更新</th>
                </tr>
              </thead>
              <tbody v-for="g in groups" :key="g.path">
                <tr v-if="grouped" class="group-row">
                  <th scope="rowgroup" colspan="5">
                    <span>{{ g.name }}</span
                    ><span class="n-num">{{ g.rows.length }} 条</span>
                  </th>
                </tr>
                <tr v-for="r in g.rows" :key="r.id" :class="{ selected: r.id === selected }">
                  <td>
                    <input
                      v-model="checked"
                      type="checkbox"
                      :value="r.id"
                      :aria-label="`选择 ${r.title}`"
                    />
                  </td>
                  <th scope="row">
                    <button class="row-main" @click="choose(r.id)">
                      <span class="title"
                        ><span class="title-text">{{ r.title || '未命名线程' }}</span
                        ><span
                          v-if="r.provider !== catalog.provider"
                          class="mismatch"
                          role="img"
                          aria-label="Provider 与当前连接不同"
                          title="Provider 与当前连接不同"
                          ><Icon name="alert" :size="13" /></span
                      ></span>
                      <span class="meta"
                        >{{ grouped ? '' : `${projectName(r.cwd)} · `
                        }}{{ r.model || '模型未记录' }} · {{ r.provider || 'Provider 未记录'
                        }}{{ r.archived ? ' · 已归档' : '' }}</span
                      >
                    </button>
                  </th>
                  <td class="end n-num">{{ compact(r.tokens) }}</td>
                  <td class="end n-num">{{ cacheRate(r.id) }}</td>
                  <td class="end n-num time">{{ date(r.updatedAt) }}</td>
                </tr>
              </tbody>
            </table>
            <div v-if="!filtered.length" class="n-empty">
              <Icon name="search" :size="28" />
              <h3>没有匹配的线程</h3>
              <p>试试其他关键词或调整筛选范围。</p>
            </div>
          </div>
          <footer class="list-foot">
            <span>每页 40 条</span>
            <span class="pager"
              ><button
                class="n-btn small icon"
                aria-label="上一页"
                :disabled="page <= 1"
                @click="page--"
              >
                ‹</button
              ><span class="n-num">{{ pad(page) }} / {{ pad(pages) }}</span
              ><button
                class="n-btn small icon"
                aria-label="下一页"
                :disabled="page >= pages"
                @click="page++"
              >
                ›
              </button></span
            >
          </footer>
        </section>

        <aside
          v-if="showDetail"
          class="n-panel raised detail"
          data-corner="tr"
          aria-label="线程详情"
        >
          <template v-if="current">
            <div class="detail-top">
              <span class="n-label">Record · {{ projectName(current.cwd) }}</span
              ><button class="n-btn small icon" aria-label="关闭详情" @click="showDetail = false">
                <Icon name="close" :size="14" />
              </button>
            </div>
            <h2>{{ current.title || '未命名线程' }}</h2>
            <div class="tags">
              <span class="n-tag">{{ current.archived ? '已归档' : '未归档' }}</span
              ><span class="n-tag">{{ detail?.turns ?? '—' }} 轮</span
              ><span class="n-tag n-num">{{ current.provider || 'Provider 未记录' }}</span
              ><span v-if="current.provider !== catalog.provider" class="n-tag caution"
                >与当前连接不同</span
              >
            </div>
            <div
              class="n-tabs"
              role="tablist"
              aria-label="线程详情分类"
              @keydown="
                (event: KeyboardEvent) => {
                  if (event.key === 'ArrowRight' || event.key === 'ArrowLeft') {
                    event.preventDefault()
                    const tabs = ['usage', 'tools', 'metadata', 'messages']
                    tab = tabs[(tabs.indexOf(tab) + (event.key === 'ArrowRight' ? 1 : 3)) % 4]!
                    const buttons = (event.currentTarget as HTMLElement).querySelectorAll('button')
                    buttons[tabs.indexOf(tab)]?.focus()
                  }
                }
              "
            >
              <button
                v-for="t in [
                  { v: 'usage', t: '用量' },
                  { v: 'tools', t: '工具' },
                  { v: 'metadata', t: '元数据' },
                  { v: 'messages', t: '正文' },
                ]"
                :key="t.v"
                role="tab"
                :aria-selected="tab === t.v"
                :tabindex="tab === t.v ? 0 : -1"
                @click="tab = t.v"
              >
                {{ t.t }}
              </button>
            </div>
            <div v-if="detailBusy" class="n-empty" role="status">
              <Icon name="refresh" class="spinning" />正在解析所选记录…
            </div>
            <p v-else-if="detailError" class="n-note negative" role="alert">
              <span>{{ detailError }}</span>
            </p>
            <template v-else-if="detail">
              <p v-for="w in detail.warnings" :key="w" class="n-note caution">
                <span>{{ w }}</span>
              </p>
              <p v-if="detail.encrypted" class="n-note caution">
                <span>包含加密历史。切换 Provider 后不保证能继续使用。</span>
              </p>
              <div v-if="tab === 'usage'" class="usage">
                <div class="usage-head">
                  <RingGauge :value="cacheShare" />
                  <div>
                    <div class="n-num total">{{ compact(detail.usage?.total ?? null) }}</div>
                    <div class="hint">
                      已记录 Token · 缓存
                      {{ cacheShare === null ? '—' : `${(cacheShare * 100).toFixed(1)}%` }} ·
                      {{ detail.complete ? '已解析' : '部分 / 未知' }}
                    </div>
                  </div>
                </div>
                <div v-if="detail.usage" class="token-bar" aria-label="Token 构成">
                  <i
                    v-for="(n, i) in segments"
                    :key="i"
                    :class="`segment-${i}`"
                    :style="{ width: `${segmentTotal ? (n / segmentTotal) * 100 : 0}%` }"
                  />
                </div>
                <dl class="facts">
                  <div v-for="(n, i) in segments" :key="i">
                    <dt><i :class="`segment-${i}`" />{{ segmentLabels[i] }}</dt>
                    <dd class="n-num">{{ compact(n) }}</dd>
                  </div>
                  <div>
                    <dt>记录文件</dt>
                    <dd class="n-num">{{ bytes(detail.bytes) }}</dd>
                  </div>
                  <div>
                    <dt>更新</dt>
                    <dd class="n-num">{{ date(current.updatedAt) }}</dd>
                  </div>
                </dl>
                <p class="note">
                  累计快照取最后一次记录，不将重复快照相加。与索引统计可能存在更新时间差。
                </p>
                <UsageHistory :detail="detail" />
              </div>
              <div v-else-if="tab === 'tools'" class="tools">
                <div v-for="tool in detail.tools" :key="tool.name">
                  <code>{{ tool.name }}</code
                  ><b class="n-num">{{ tool.count }}</b>
                </div>
                <p v-if="!detail.tools.length" class="note">没有解析到工具调用。</p>
              </div>
              <dl v-else-if="tab === 'metadata'" class="metadata">
                <template
                  v-for="(v, k) in {
                    ID: current.id,
                    项目: current.cwd,
                    Provider: current.provider,
                    模型: detail.models.join(' / ') || current.model || '未知',
                    来源: current.source,
                    创建: date(current.createdAt),
                    更新: date(current.updatedAt),
                    文件: detail.resolvedPath || current.rolloutPath,
                    格式: detail.compressed ? 'Zstandard 压缩记录' : 'JSONL',
                  }"
                  :key="k"
                  ><dt>{{ k }}</dt>
                  <dd>{{ v }}</dd></template
                >
              </dl>
              <div v-else class="messages">
                <article v-for="(m, i) in detail.messages" :key="i">
                  <b class="n-label">{{ m.role }}</b>
                  <p>{{ m.text }}</p>
                </article>
                <p v-if="!detail.messages.length" class="note">没有可展示的消息正文。</p>
              </div>
            </template>
            <footer class="detail-actions">
              <button class="n-btn light" :disabled="!detail" @click="tab = 'messages'">
                <Icon name="book" :size="14" />查看对话
              </button>
              <button class="n-btn" @click="copy"><Icon name="copy" :size="14" />ID</button
              ><button class="n-btn" :disabled="!detail || detailBusy" @click="download('md')">
                <Icon name="download" :size="14" />Markdown</button
              ><button class="n-btn" :disabled="!detail || detailBusy" @click="download('json')">
                JSON
              </button>
            </footer>
          </template>
          <div v-else class="n-empty">选择一条线程查看详情。</div>
        </aside>
      </div>
      <footer class="statusbar n-num">
        <span><i />{{ catalog.source === 'demo' ? 'DEMO' : 'LOCAL' }} · {{ catalog.database }}</span
        ><span>上下文留在本机，按需读取，不上传</span
        ><span>索引读取 {{ date(catalog.checkedAt) }}</span>
      </footer>
    </template>
    <CockpitRepair
      v-if="inspecting"
      :total="rows.length"
      :selected="checked"
      @close="inspecting = false"
    />
    <Modal v-if="plan" title="确认索引变更" @close="!busy && (plan = null)"
      ><div class="plan">
        <p v-if="plan.targetProvider">
          目标 Provider：<strong>{{ plan.targetProvider }}</strong> · 范围
          {{ plan.selectedCount }} 条主对话
        </p>
        <p v-for="w in plan.warnings" :key="w" class="n-note caution">
          <span>{{ w }}</span>
        </p>
        <div v-if="plan.upstreamReport" class="diff" aria-label="线程修复预览报告">
          <div>
            <b>线程修复引擎</b
            ><span
              >数据库更新 {{ plan.upstreamReport.updatedSqliteRowCount ?? 0 }} 项；文件时间调整
              {{ plan.upstreamReport.changedRolloutFileCount ?? 0 }} 项</span
            ><span
              >目录新增 {{ plan.upstreamReport.insertedCatalogRowCount ?? 0 }} 项、移除
              {{ plan.upstreamReport.removedCatalogRowCount ?? 0 }} 项；全局状态
              {{ plan.upstreamReport.updatedGlobalStateEntryCount ?? 0 }} 项</span
            ><span
              >跳过文件 {{ plan.upstreamReport.skippedRolloutFileCount ?? 0 }} 项、数据库
              {{ plan.upstreamReport.skippedSqliteFileCount ?? 0 }} 项</span
            >
          </div>
        </div>
        <details v-if="plan.upstreamReport">
          <summary>查看上游完整报告</summary>
          <pre class="report">{{ JSON.stringify(plan.upstreamReport, null, 2) }}</pre>
        </details>
        <div class="diff">
          <div v-for="c in plan.changes" :key="c.id">
            <b>{{ c.title }}</b
            ><code>{{ c.before }} → {{ c.after }}</code>
          </div>
        </div>
        <p v-if="plan.rollouts?.length">
          另有 {{ plan.rollouts.length }} 个会话文件元数据将迁移，原文件已保存在预览备份中。
        </p>
        <p v-if="plan.visibilityChanges">
          另有
          {{ plan.visibilityChanges }} 项可见性标记、派生索引或文件时间戳调整，聊天文件内容不变。
        </p>
        <div v-if="plan.metadataChanges?.length" class="diff">
          <div v-for="m in plan.metadataChanges" :key="`${m.id}:${m.field}`">
            <b>{{ rows.find((r) => r.id === m.id)?.title || m.id }} · {{ m.field }}</b>
            <code
              >{{ m.before === null ? 'NULL' : String(m.before).slice(0, 80) || '空' }} →
              {{ String(m.after ?? 'NULL').slice(0, 80) }}</code
            >
          </div>
        </div>
        <div v-if="plan.indexChanges?.length" class="diff">
          <div v-for="i in plan.indexChanges" :key="`${i.database}:${i.table}:${i.id}`">
            <b>{{ i.id }} · {{ i.table }}</b
            ><code>{{ i.database }}</code
            ><code>{{ i.before || '空' }} → {{ i.after }}</code>
          </div>
        </div>
        <div v-if="plan.fileTimeChanges?.length" class="diff">
          <div v-for="t in plan.fileTimeChanges" :key="t.path">
            <b>会话文件修改时间</b><code>{{ t.path }}</code>
            <code
              >{{ new Date(t.before).toLocaleString('zh-CN') }} →
              {{ new Date(t.after).toLocaleString('zh-CN') }}</code
            >
          </div>
        </div>
        <p v-if="!plan.changes.length && !plan.rollouts?.length && !plan.visibilityChanges">
          没有需要修改的记录。
        </p>
        <label class="confirm"
          ><input v-model="confirmed" type="checkbox" />我已核对所选线程、目标 Provider
          和上述修改范围。</label
        >
        <p v-if="error" role="alert" class="n-note negative">
          <span>{{ error }}</span>
        </p>
        <button
          class="n-btn primary"
          :disabled="
            !confirmed ||
            (!plan.changes.length && !plan.rollouts?.length && !plan.visibilityChanges) ||
            busy
          "
          @click="apply"
        >
          {{ busy ? '执行中…' : '保存备份并执行' }}
        </button>
      </div></Modal
    >
    <Modal v-if="backupOpen" title="索引操作备份" @close="backupOpen = false"
      ><div class="plan">
        <p>备份只保存本次修改字段；回滚前重新检查外部变化。</p>
        <div class="backups">
          <div v-for="b in backups" :key="b.id">
            <span>{{ date(b.createdAt) }} · {{ b.action }} · {{ b.count }} 条</span
            ><button class="n-btn small" @click="restore(b.id)">预览回滚</button>
          </div>
          <p v-if="!backups.length" class="note">还没有索引操作备份。</p>
        </div>
      </div></Modal
    >
  </section>
</template>
