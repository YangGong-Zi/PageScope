<template>
  <el-dialog
    v-model="visible"
    :title="t('settings.title')"
    width="440px"
    align-center
    class="settings-dialog"
  >
    <div class="settings">
      <div class="settings__row">
        <div class="settings__label">
          <span class="settings__label-text">{{ t('theme.label') }}</span>
          <span class="settings__hint">{{ t('settings.themeHint') }}</span>
        </div>
        <el-radio-group
          :model-value="themeMode"
          class="settings__control"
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
      </div>

      <div class="settings__row">
        <div class="settings__label">
          <span class="settings__label-text">{{ t('locale.label') }}</span>
          <span class="settings__hint">{{ t('settings.localeHint') }}</span>
        </div>
        <el-radio-group
          :model-value="locale"
          class="settings__control"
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
      </div>
    </div>

    <template #footer>
      <div class="settings__footer">
        <span class="settings__shortcut">
          {{ t('settings.shortcutHint', { keys: settingsShortcutLabel }) }}
        </span>
        <el-button type="primary" @click="visible = false">
          {{ t('settings.done') }}
        </el-button>
      </div>
    </template>
  </el-dialog>
</template>

<script setup lang="ts">
/**
 * 设置弹窗 —— 主题与语言。
 *
 * 两个设置都即时生效并写入 localStorage（见 theme.ts / i18n/index.ts），
 * 弹窗只负责选择，不需要「保存」按钮。
 */
import type { Component } from 'vue'
import { useI18n } from 'vue-i18n'
import { Monitor, Moon, Sunny } from '@element-plus/icons-vue'
import { setThemeMode, themeMode, type ThemeMode } from '@/theme'
import { SUPPORTED_LOCALES, setLocale, type Locale } from '@/i18n'
import { settingsShortcutLabel } from '@/utils/platform'

const visible = defineModel<boolean>({ default: false })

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
.settings {
  display: flex;
  flex-direction: column;
  gap: 22px;
  padding: 4px 0;
}

.settings__row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
}

.settings__label {
  display: flex;
  flex-direction: column;
  gap: 3px;
  min-width: 0;
}

.settings__label-text {
  color: var(--app-text);
  font-size: 14px;
}

.settings__hint {
  color: var(--app-text-muted);
  font-size: 12px;
  line-height: 1.4;
}

.settings__control {
  flex-shrink: 0;
}

.settings__control :deep(.el-radio-button__inner) {
  display: inline-flex;
  align-items: center;
  gap: 6px;
}

.settings__footer {
  display: flex;
  align-items: center;
  justify-content: space-between;
}

.settings__shortcut {
  color: var(--app-text-faint);
  font-size: 12px;
  letter-spacing: 0.08em;
}
</style>
