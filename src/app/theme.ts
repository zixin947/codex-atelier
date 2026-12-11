import { readonly, ref } from 'vue'

export interface BackgroundOptions {
  enabled: boolean
  animated: boolean
  trail: boolean
  watermark: boolean
}
const backgroundKey = 'atelier.appearance.endfieldBackground'
const defaults: BackgroundOptions = { enabled: true, animated: true, trail: true, watermark: true }
function savedBackground(): BackgroundOptions {
  try {
    const value: unknown = JSON.parse(localStorage.getItem(backgroundKey) ?? 'null')
    if (value === null || typeof value !== 'object') return { ...defaults }
    const candidate = value as Record<string, unknown>
    const boolean = (key: keyof BackgroundOptions): boolean =>
      typeof candidate[key] === 'boolean' ? candidate[key] : defaults[key]
    return {
      enabled: boolean('enabled'),
      animated: boolean('animated'),
      trail: boolean('trail'),
      watermark: boolean('watermark'),
    }
  } catch {
    return { ...defaults }
  }
}
const background = ref<BackgroundOptions>(savedBackground())
export const backgroundOptions = readonly(background)
export function updateBackground(patch: Partial<BackgroundOptions>): boolean {
  background.value = { ...background.value, ...patch }
  try {
    localStorage.setItem(backgroundKey, JSON.stringify(background.value))
    return true
  } catch {
    return false
  }
}
/* 只保留终末地一套外观。旧样式表仍按 [data-theme='endfield'] 选择，所以根节点继续带这个属性；
   早先保存的皮肤偏好（含千禧机壳）一律忽略。 */
export function initializeTheme() {
  document.documentElement.dataset.theme = 'endfield'
}
