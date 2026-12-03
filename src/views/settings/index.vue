<template>
  <el-config-provider :locale="elementLocale">
    <main class="settings-page">
      <section class="setting-row">
        <div class="setting-row__label">
          <span class="setting-row__title">{{ t('theme.label') }}</span>
          <span class="setting-row__hint">{{ t('settings.themeHint') }}</span>
        </div>
        <el-radio-group
          :model-value="themeMode"
          class="setting-row__control"
          @change="onThemeChange"
        >
          <el-radio-button
            v-for="item in THEME_OPTIONS"
            :key="item.value"
            :value="item.value"
          >
            <el-icon><component :is="item.icon" /></el-icon>
            <span>{{ t(item.labelKey) }}</span>
          </el-radio-button>
        </el-radio-group>
      </section>

      <section class="setting-row">
        <div class="setting-row__label">
          <span class="setting-row__title">{{ t('locale.label') }}</span>
          <span class="setting-row__hint">{{ t('settings.localeHint') }}</span>
        </div>
        <el-radio-group
          :model-value="locale"
          class="setting-row__control"
          @change="onLocaleChange"
        >
          <el-radio-button
            v-for="item in LOCALE_OPTIONS"
            :key="item.value"
            :value="item.value"
          >
            {{ t(item.labelKey) }}
          </el-radio-button>
        </el-radio-group>
      </section>
    </main>
  </el-config-provider>
</template>

<script setup lang="ts">
/**
 * 设置窗口 —— 独立 WebviewWindow（label: settings）。
 *
 * 与主窗口共享 localStorage 和主题/i18n 状态：
 * 改动会通过 Tauri 事件广播到其他窗口，立即生效。
 */
import type { Component } from 'vue'
import { useI18n } from 'vue-i18n'
import { Monitor, Moon, Sunny } from '@element-plus/icons-vue'
import { setThemeMode, themeMode, type ThemeMode } from '@/theme'
import { SUPPORTED_LOCALES, elementLocale, setLocale, type Locale } from '@/i18n'

const { t, locale } = useI18n()

const THEME_OPTIONS: Array<{
  value: ThemeMode
  labelKey: string
  icon: Component
}> = [
  { value: 'system', labelKey: 'theme.system', icon: Monitor },
  { value: 'light', labelKey: 'theme.light', icon: Sunny },
  { value: 'dark', labelKey: 'theme.dark', icon: Moon },
]

const LOCALE_OPTIONS = SUPPORTED_LOCALES.map((value) => ({
  value,
  labelKey: value === 'zh-CN' ? 'locale.zhCN' : 'locale.enUS',
}))

type RadioValue = string | number | boolean | undefined

const onThemeChange = (value: RadioValue) => {
  setThemeMode(value as ThemeMode)
}

const onLocaleChange = (value: RadioValue) => {
  setLocale(value as Locale)
}
</script>

<style scoped>
.settings-page {
  display: flex;
  flex-direction: column;
  gap: 24px;
  min-height: 100%;
  padding: 28px;
  box-sizing: border-box;
  color: var(--app-text);
  font-family: system-ui, -apple-system, 'PingFang SC', sans-serif;
}

.setting-row {
  display: flex;
  align-items: flex-start;
  gap: 16px;
  flex-wrap: wrap;
  padding-bottom: 22px;
  border-bottom: 1px solid var(--app-border);
}

.setting-row:last-child {
  padding-bottom: 0;
  border-bottom: 0;
}

.setting-row__label {
  display: flex;
  flex-direction: column;
  gap: 3px;
  min-width: 0;
}

.setting-row__title {
  font-size: 14px;
}

.setting-row__hint {
  color: var(--app-text-muted);
  font-size: 12px;
  line-height: 1.4;
}

.setting-row__control {
  flex-shrink: 0;
  margin-left: auto;
}

.setting-row__control :deep(.el-radio-button__inner) {
  display: inline-flex;
  align-items: center;
  gap: 6px;
}
</style>
