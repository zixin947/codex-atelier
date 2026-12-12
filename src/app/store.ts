import { defineStore } from 'pinia'
import { ref } from 'vue'
/* 全局只保留右下角的操作回执；各页面自己的数据由各自的 service 读取。 */
export const useAtelier = defineStore('atelier', () => {
  const notice = ref('')
  let timer: ReturnType<typeof setTimeout>
  function notify(message: string) {
    notice.value = message
    clearTimeout(timer)
    timer = setTimeout(() => (notice.value = ''), 4500)
  }
  return { notice, notify }
})
