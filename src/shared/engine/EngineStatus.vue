<script setup lang="ts">
/* 引擎数据的三种未就绪状态：读取中、读取失败、（就绪后）操作结果。 */
import { isTauri } from '@tauri-apps/api/core'
import Icon from '../components/Icon.vue'
defineProps<{
  loading?: boolean
  error?: string
  empty?: boolean
  notice?: string
  failure?: string
}>()
const emit = defineEmits<{ retry: []; dismiss: [] }>()
</script>

<template>
  <p v-if="error" class="n-note negative" role="alert">
    <span>{{ error }}</span>
    <button v-if="isTauri()" type="button" class="n-link" @click="emit('retry')">重试</button>
  </p>
  <p v-else-if="loading && empty" class="n-note" role="status"><span>正在读取本机引擎…</span></p>
  <p v-if="failure" class="n-note negative" role="alert">
    <span>{{ failure }}</span>
    <button type="button" aria-label="关闭提示" @click="emit('dismiss')">
      <Icon name="close" :size="12" />
    </button>
  </p>
  <p v-else-if="notice" class="n-note positive" role="status">
    <span>{{ notice }}</span>
    <button type="button" aria-label="关闭提示" @click="emit('dismiss')">
      <Icon name="close" :size="12" />
    </button>
  </p>
</template>
