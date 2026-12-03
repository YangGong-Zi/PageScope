/**
 * 国际化入口。
 *
 * 语言选择顺序：localStorage 里记住的选择 → 系统语言 → 简体中文。
 * 系统语言只区分中文/英文，其他语言统一回落到中文。
 *
 * 组件内用 `useI18n()`；setup 之外的模块（desktop/）用 `i18n.global.t()`。
 */
import { computed } from 'vue'
import { isTauri } from '@tauri-apps/api/core'
import { emit, listen } from '@tauri-apps/api/event'
import { createI18n } from 'vue-i18n'

import elementEn from 'element-plus/es/locale/lang/en'
import elementZhCn from 'element-plus/es/locale/lang/zh-cn'

import enUS from './locales/en-US'
import zhCN from './locales/zh-CN'

export const SUPPORTED_LOCALES = ['zh-CN', 'en-US'] as const
export type Locale = (typeof SUPPORTED_LOCALES)[number]

const STORAGE_KEY = 'pagescope.locale'
const LOCALE_EVENT = 'pagescope:locale'

const isLocale = (value: string | null | undefined): value is Locale =>
  value === 'zh-CN' || value === 'en-US'

function detectLocale(): Locale {
  if (typeof window === 'undefined') return 'zh-CN'

  const stored = window.localStorage.getItem(STORAGE_KEY)
  if (isLocale(stored)) return stored

  const system = window.navigator.language.toLowerCase()
  if (system.startsWith('zh')) return 'zh-CN'
  if (system.startsWith('en')) return 'en-US'
  return 'zh-CN'
}

export const i18n = createI18n({
  legacy: false,
  locale: detectLocale(),
  fallbackLocale: 'zh-CN',
  messages: {
    'zh-CN': zhCN,
    'en-US': enUS,
  },
})

const ELEMENT_LOCALES = {
  'zh-CN': elementZhCn,
  'en-US': elementEn,
} as const

/** 给 <el-config-provider> 用，跟随 i18n 的 locale 切换 Element Plus 内置文案。 */
export const elementLocale = computed(
  () => ELEMENT_LOCALES[i18n.global.locale.value as Locale],
)

function applyLocale(locale: Locale, persist: boolean): void {
  i18n.global.locale.value = locale
  if (typeof document !== 'undefined') {
    document.documentElement.lang = locale
  }
  if (persist && typeof window !== 'undefined') {
    window.localStorage.setItem(STORAGE_KEY, locale)
  }
}

export function setLocale(locale: Locale): void {
  applyLocale(locale, true)

  // 主窗口和设置窗口是两个独立 webview，靠事件让另一边立即跟随。
  if (isTauri()) void emit(LOCALE_EVENT, locale)
}

if (isTauri()) {
  void listen<Locale>(LOCALE_EVENT, (event) => {
    if (!isLocale(event.payload)) return
    applyLocale(event.payload, true)
  })
}

// 首屏就把 <html lang> 对齐到实际语言，不要一直停在 index.html 写死的值。
if (typeof document !== 'undefined') {
  document.documentElement.lang = i18n.global.locale.value
}
