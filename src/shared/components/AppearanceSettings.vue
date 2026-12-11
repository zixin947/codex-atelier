<script setup lang="ts">
import { ref } from 'vue'
import { backgroundOptions, updateBackground, type BackgroundOptions } from '../../app/theme'
import { startupAnimationEnabled, setStartupAnimationEnabled } from '../../app/startup'
const emit = defineEmits<{ previewStartup: [] }>()
const saved = ref(true)
function toggleBackground(key: keyof BackgroundOptions) {
  saved.value = updateBackground({ [key]: !backgroundOptions.value[key] })
}
function toggleStartup() {
  saved.value = setStartupAnimationEnabled(!startupAnimationEnabled.value)
}
</script>
<template>
  <fieldset class="appearance-settings">
    <legend>外观 <span>APPEARANCE</span></legend>
    <div class="background-options">
      <span class="background-options-heading"
        >环形首页背景 <small>原创测绘网格 · 低速重绘</small></span
      >
      <label
        ><input
          type="checkbox"
          :checked="backgroundOptions.enabled"
          @change="toggleBackground('enabled')"
        />完整背景</label
      >
      <label
        ><input
          type="checkbox"
          :checked="backgroundOptions.animated"
          :disabled="!backgroundOptions.enabled"
          @change="toggleBackground('animated')"
        />背景动画</label
      >
      <label
        ><input
          type="checkbox"
          :checked="backgroundOptions.trail"
          :disabled="!backgroundOptions.enabled || !backgroundOptions.animated"
          @change="toggleBackground('trail')"
        />鼠标扰动</label
      >
      <label
        ><input
          type="checkbox"
          :checked="backgroundOptions.watermark"
          :disabled="!backgroundOptions.enabled"
          @change="toggleBackground('watermark')"
        />背景标记</label
      >
      <p>系统开启“减少动态效果”时，背景与侧栏图标动画自动静止。</p>
    </div>
    <div class="startup-options">
      <label
        ><input
          type="checkbox"
          :checked="startupAnimationEnabled"
          @change="toggleStartup"
        />启动加载动画</label
      >
      <button type="button" class="button" @click="emit('previewStartup')">预览开屏</button>
      <p>每次启动播放一次；可按 Esc 跳过。系统开启“减少动态效果”时自动跳过。</p>
    </div>
    <p class="preference-note" role="status">
      {{ saved ? '设置即时生效并自动记住。' : '设置已生效，当前环境无法保存偏好。' }}
    </p>
  </fieldset>
</template>
<style scoped>
.appearance-settings {
  min-width: 0;
  margin: var(--space-4) 0;
  padding: 0;
  border: 0;
}
.appearance-settings legend {
  margin-bottom: var(--space-2);
  font-size: 11px;
  font-weight: 700;
  color: var(--ink);
}
.appearance-settings legend span {
  margin-left: var(--space-2);
  font: 9px var(--font-mono);
  letter-spacing: 0.12em;
  color: var(--faint);
}
.startup-options,
.background-options {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: var(--space-2) var(--space-3);
  margin-top: var(--space-3);
  padding: var(--space-3);
  border: 1px solid var(--hairline);
  border-radius: var(--radius-control);
  background: var(--inset);
}
.startup-options {
  grid-template-columns: 1fr auto;
  align-items: center;
}
.background-options-heading {
  grid-column: 1 / -1;
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: var(--space-2);
  padding-bottom: var(--space-2);
  border-bottom: 1px solid var(--hairline);
  font-size: 11px;
  font-weight: 700;
  color: var(--ink);
}
.background-options-heading small {
  font-size: 9px;
  font-weight: 400;
  letter-spacing: 0.04em;
  color: var(--faint);
}
.startup-options label,
.background-options label {
  display: inline-flex;
  align-items: center;
  gap: var(--space-2);
  font-size: 11px;
  color: var(--ink);
  cursor: pointer;
}
.background-options input,
.startup-options input {
  width: 14px;
  height: 14px;
  margin: 0;
  accent-color: var(--ink);
}
.startup-options .button {
  min-height: 28px;
  padding: 0 10px;
  font-size: 11px;
}
.startup-options p,
.background-options p {
  grid-column: 1 / -1;
  margin: 0;
  font-size: 10px;
  line-height: 1.6;
  color: var(--muted);
}
.preference-note {
  margin: var(--space-3) 0 0;
  font-size: 10px;
  color: var(--muted);
}
@media (max-width: 520px) {
  .startup-options,
  .background-options {
    grid-template-columns: 1fr;
  }
}
</style>
