<script setup lang="ts">
/* 断开前的改动清单：每个文件列出恢复后的行，− 为移除，↺ 为恢复的原值。 */
import { ref } from 'vue'
import type { FileChange } from '../../types/engine'

defineProps<{ changes: FileChange[] }>()
const opened = ref(new Set<string>())
const FEW = 8
</script>

<template>
  <div class="changes">
    <section v-for="change in changes" :key="change.path" class="file">
      <header>
        <span class="n-num">{{ change.path }}</span>
        <span v-if="change.created" class="n-tag caution">将删除</span>
        <span v-else-if="change.removed" class="n-tag">将重新创建</span>
      </header>
      <ol>
        <li
          v-for="(line, index) in (change.lines ?? []).slice(
            0,
            opened.has(change.path) ? undefined : FEW,
          )"
          :key="index"
          :class="line.op === '-' ? 'gone' : 'back'"
          :title="line.was ? `当前：${line.was}` : undefined"
        >
          <span class="op">{{ line.op === '-' ? '−' : '↺' }}</span
          ><code>{{ line.text }}</code>
        </li>
      </ol>
      <button
        v-if="(change.lines?.length ?? 0) > FEW && !opened.has(change.path)"
        type="button"
        class="n-link more"
        @click="opened = new Set([...opened, change.path])"
      >
        还有 {{ change.lines!.length - FEW }} 行
      </button>
    </section>
  </div>
</template>

<style scoped>
.changes {
  display: flex;
  flex-direction: column;
  gap: 10px;
  max-height: 360px;
  overflow: auto;
}
.file {
  border: 1px solid var(--hairline);
  background: var(--screen);
}
header {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
  padding: 8px 10px;
  border-bottom: 1px solid var(--hairline);
  font-size: 12px;
  overflow-wrap: anywhere;
}
ol {
  margin: 0;
  padding: 6px 0;
  list-style: none;
}
li {
  display: flex;
  gap: 8px;
  padding: 1px 10px;
  font: 11px/1.7 var(--font-data);
  white-space: pre-wrap;
  overflow-wrap: anywhere;
}
li.gone {
  color: var(--negative);
}
li.back {
  color: var(--positive);
}
.op {
  flex-shrink: 0;
  width: 12px;
}
.more {
  margin: 0 10px 8px;
  font-size: 11px;
}
</style>
