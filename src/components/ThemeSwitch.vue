<template>
  <div class="theme-switch" role="group" :aria-label="t('theme.label')">
    <el-tooltip
      v-for="item in OPTIONS"
      :key="item.value"
      :content="t(item.labelKey)"
      placement="bottom"
    >
      <button
        type="button"
        class="theme-switch__btn"
        :class="{ 'is-active': themeMode === item.value }"
        :aria-label="t(item.labelKey)"
        :aria-pressed="themeMode === item.value"
        @click="setThemeMode(item.value)"
      >
        <el-icon><component :is="item.icon" /></el-icon>
      </button>
    </el-tooltip>
  </div>
</template>

<script setup lang="ts">
/**
 * 主题切换 —— 顶栏右侧的三段式按钮：跟随系统 / 浅色 / 深色。
 *
 * 状态直接读写 theme.ts（类似 LocaleSwitch 读写 i18n），切换后整个界面立即生效。
 */
import type { Component } from 'vue'
import { useI18n } from 'vue-i18n'
import { Monitor, Moon, Sunny } from '@element-plus/icons-vue'
import { setThemeMode, themeMode, type ThemeMode } from '@/theme'

const { t } = useI18n()

const OPTIONS: Array<{
  value: ThemeMode
  labelKey: string
  icon: Component
}> = [
  { value: 'system', labelKey: 'theme.system', icon: Monitor },
  { value: 'light', labelKey: 'theme.light', icon: Sunny },
  { value: 'dark', labelKey: 'theme.dark', icon: Moon },
]
</script>

<style scoped>
.theme-switch {
  display: inline-flex;
  align-items: center;
  gap: 2px;
  padding: 2px;
  border: 1px solid var(--app-border);
  border-radius: 7px;
  background: var(--app-surface-subtle);
}

.theme-switch__btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 24px;
  height: 24px;
  padding: 0;
  border: 0;
  border-radius: 5px;
  background: transparent;
  color: var(--app-text-muted);
  font-size: 14px;
  cursor: pointer;
  transition: background-color 0.15s, color 0.15s;
}

.theme-switch__btn:hover {
  color: var(--app-text);
}

.theme-switch__btn.is-active {
  background: var(--app-surface);
  color: var(--app-accent);
  box-shadow: 0 1px 2px rgb(0 0 0 / 12%);
}

.theme-switch__btn:focus-visible {
  outline: 2px solid var(--app-accent);
  outline-offset: 1px;
}
</style>
