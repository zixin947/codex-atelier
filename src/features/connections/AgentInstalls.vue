<script setup lang="ts">
/* 引擎认识、本机还没装的 Agent：列出官方安装命令供复制。只读，不替用户执行安装。 */
import { ref } from 'vue'
import { engine } from '../../services/engine'
import type { AgentInstall } from '../../types/engine'
import { useEngineResource } from '../../shared/engine/resource'

const { data, error, reload } = useEngineResource(() =>
  engine.get<AgentInstall[]>('agents/install'),
)
const open = ref(false)
const copied = ref('')

async function copy(command: string) {
  try {
    await navigator.clipboard.writeText(command)
    copied.value = command
  } catch {
    copied.value = ''
  }
}
</script>

<template>
  <section v-if="data?.length || error" class="installs">
    <button type="button" class="fold" :aria-expanded="open" @click="open = !open">
      <span
        >安装其他 Agent<template v-if="data">（{{ data.length }}）</template></span
      >
      <span class="chev" aria-hidden="true" />
    </button>
    <div v-if="open" class="n-panel list">
      <p v-if="error" class="n-note negative">
        <span>读不到安装清单：{{ error }}</span>
        <button type="button" class="n-link" @click="reload">重试</button>
      </p>
      <ul v-else>
        <li v-for="item in data" :key="item.id">
          <span class="name">{{ item.name }}</span>
          <span class="commands">
            <span v-for="cmd in item.commands" :key="cmd.command" class="cmd">
              <span class="n-label">{{ cmd.via }}</span>
              <code class="n-num">{{ cmd.command }}</code>
              <button type="button" class="n-link" @click="copy(cmd.command)">
                {{ copied === cmd.command ? '已复制' : '复制' }}
              </button>
            </span>
          </span>
        </li>
      </ul>
      <p class="n-help">在终端里装好后，回到这里点「重新扫描」。</p>
    </div>
  </section>
</template>

<style scoped>
.fold {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  padding: 4px 0;
  border: 0;
  background: transparent;
  color: var(--muted);
  font-size: 12px;
}
.fold:hover {
  color: var(--ink);
}
.fold:focus-visible {
  outline: 2px solid var(--focus);
  outline-offset: 2px;
}
.chev {
  width: 6px;
  height: 6px;
  border-right: 1.5px solid currentColor;
  border-bottom: 1.5px solid currentColor;
  transform: translateY(-2px) rotate(45deg);
}
.fold[aria-expanded='true'] .chev {
  transform: translateY(1px) rotate(-135deg);
}
.list {
  margin-top: 8px;
  padding: 6px 16px 12px;
}
ul {
  margin: 0;
  padding: 0;
  list-style: none;
}
li {
  display: grid;
  grid-template-columns: 160px minmax(0, 1fr);
  gap: 12px;
  padding: 10px 0;
  border-bottom: 1px solid var(--hairline);
}
.name {
  color: var(--ink);
  font-size: 13px;
}
.commands {
  display: grid;
  gap: 6px;
  min-width: 0;
}
.cmd {
  display: grid;
  grid-template-columns: 44px minmax(0, 1fr) auto;
  gap: 10px;
  align-items: baseline;
}
code {
  overflow-wrap: anywhere;
  color: var(--ink);
  font-size: 12px;
}
.n-help {
  margin: 10px 0 0;
}
</style>
