import { onMounted, onUnmounted, ref, shallowRef } from 'vue'
import { ensureEngine, messageOf } from '../../services/engine'

/* 一份来自引擎的数据：进入页面即读取，失败停在错误态等用户重试，卸载后不再写状态。
   后发出的读取总是覆盖先发出的，避免筛选切换时旧结果盖掉新结果。 */
export function useEngineResource<T>(load: () => Promise<T>) {
  const data = shallowRef<T | null>(null)
  const error = ref('')
  const loading = ref(false)
  let alive = true
  let turn = 0

  async function reload() {
    const mine = ++turn
    loading.value = true
    error.value = ''
    try {
      await ensureEngine()
      if (!alive || mine !== turn) return
      const value = await load()
      if (alive && mine === turn) data.value = value
    } catch (e) {
      if (alive && mine === turn) error.value = messageOf(e)
    } finally {
      if (alive && mine === turn) loading.value = false
    }
  }

  /* 写操作的响应本身就是最新状态，直接采用，不再多读一次。 */
  function accept(value: T) {
    turn++
    loading.value = false
    error.value = ''
    if (alive) data.value = value
  }

  onMounted(reload)
  onUnmounted(() => {
    alive = false
  })
  return { data, error, loading, reload, accept }
}

/* 页面上的写操作：同一时刻只跑一个，记录是哪个，成功与失败都说清楚。 */
export function useEngineAction() {
  const busy = ref('')
  const notice = ref('')
  const failure = ref('')
  async function run(name: string, work: () => Promise<string | void>): Promise<boolean> {
    if (busy.value) return false
    busy.value = name
    notice.value = ''
    failure.value = ''
    try {
      notice.value = (await work()) || ''
      return true
    } catch (e) {
      failure.value = messageOf(e)
      return false
    } finally {
      busy.value = ''
    }
  }
  function dismiss() {
    notice.value = ''
    failure.value = ''
  }
  return { busy, notice, failure, run, dismiss }
}
