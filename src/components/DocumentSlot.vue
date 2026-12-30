<template>
  <div
    class="doc-slot"
    :class="{
      'doc-slot--filled': !!path,
      'doc-slot--disabled': disabled,
      'doc-slot--drop': dropActive,
    }"
  >
    <button
      type="button"
      class="doc-slot__main"
      :title="path || placeholder"
      :disabled="disabled"
      @click="emit('pick')"
    >
      <el-icon class="doc-slot__icon"><DocumentIcon /></el-icon>
      <span class="doc-slot__text">
        <span class="doc-slot__label">{{ label }}</span>
        <span class="doc-slot__name">{{ name }}</span>
      </span>
    </button>
    <button
      v-if="path"
      type="button"
      class="doc-slot__clear"
      :title="clearLabel"
      :aria-label="clearLabel"
      :disabled="disabled"
      @click.stop="emit('clear')"
    >
      <el-icon><CloseIcon /></el-icon>
    </button>
  </div>
</template>

<script setup lang="ts">
/**
 * 文档槽位 —— 顶栏里「旧版 / 新版」两侧的选择入口。
 *
 * 未选择时显示占位文案；选择后显示文件名（截断 + 完整路径 tooltip）。
 * 清除按钮只在 hover / 键盘聚焦时出现，避免常驻按钮把界面切碎。
 */
import { computed } from 'vue'
import { Close as CloseIcon, Document as DocumentIcon } from '@element-plus/icons-vue'
import { basename } from '@/utils/path'

const props = defineProps<{
  /** 槽位标签：旧版 / 新版 */
  label: string
  /** 已选文件的绝对路径；空字符串表示未选择 */
  path: string
  /** 未选择时的占位文案 */
  placeholder: string
  /** 清除按钮的无障碍文案 */
  clearLabel: string
  /** 比对进行中禁用选择与清除 */
  disabled?: boolean
  /** 文件正被拖拽悬停在此槽位上 */
  dropActive?: boolean
}>()

const emit = defineEmits<{
  pick: []
  clear: []
}>()

const name = computed(() => (props.path ? basename(props.path) : props.placeholder))
</script>

<style scoped>
.doc-slot {
  display: flex;
  align-items: center;
  flex: 1 1 0;
  min-width: 0;
  max-width: 420px;
  min-height: 44px;
  padding: 0 6px 0 10px;
  border: 1px solid var(--app-border);
  border-radius: 8px;
  background: var(--app-surface);
  transition: border-color 0.15s, box-shadow 0.15s, background-color 0.15s;
}

.doc-slot:hover,
.doc-slot:focus-within {
  border-color: var(--app-border-strong);
  box-shadow: 0 0 0 3px rgba(99, 102, 241, 0.08);
}

.doc-slot--filled {
  background: var(--app-surface-subtle);
}

.doc-slot--disabled {
  opacity: 0.6;
}

.doc-slot--drop {
  border-color: var(--app-accent);
  background: var(--app-accent-soft);
  box-shadow: 0 0 0 3px rgba(99, 102, 241, 0.18);
}

.doc-slot--drop .doc-slot__icon {
  color: var(--app-accent);
}

.doc-slot__main {
  display: flex;
  align-items: center;
  align-self: stretch;
  gap: 8px;
  flex: 1;
  min-width: 0;
  padding: 6px 4px;
  border: 0;
  background: transparent;
  color: inherit;
  font: inherit;
  text-align: left;
  cursor: pointer;
}

.doc-slot__main:disabled {
  cursor: not-allowed;
}

.doc-slot__icon {
  flex-shrink: 0;
  font-size: 16px;
  color: var(--app-accent);
}

.doc-slot:not(.doc-slot--filled) .doc-slot__icon {
  color: var(--app-text-faint);
}

.doc-slot__text {
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
  line-height: 1.2;
}

.doc-slot__label {
  font-size: 11px;
  color: var(--app-text-faint);
}

.doc-slot__name {
  overflow: hidden;
  font-size: 13px;
  color: var(--app-text);
  text-overflow: ellipsis;
  white-space: nowrap;
}

.doc-slot:not(.doc-slot--filled) .doc-slot__name {
  color: var(--app-text-muted);
}

.doc-slot__clear {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
  width: 22px;
  height: 22px;
  margin-right: 2px;
  border: 0;
  border-radius: 5px;
  background: transparent;
  color: var(--app-text-faint);
  cursor: pointer;
  opacity: 0;
  transition: opacity 0.15s, background-color 0.15s, color 0.15s;
}

.doc-slot:hover .doc-slot__clear,
.doc-slot__clear:focus-visible {
  opacity: 1;
}

.doc-slot__clear:hover:not(:disabled) {
  background: var(--app-accent-soft);
  color: var(--app-accent);
}

.doc-slot__clear:disabled {
  cursor: not-allowed;
}
</style>
