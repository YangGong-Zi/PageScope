/**
 * 明暗主题。
 *
 * 选择顺序：localStorage 里记住的选择 → 跟随系统。
 * `system` 模式会监听系统配色变化，系统切换时界面实时跟随。
 *
 * 落地方式：给 <html> 加/去 `dark` 类（Element Plus 的暗色变量挂在 `.dark` 上），
 * 同时同步 `color-scheme`，让原生滚动条、表单控件也跟着变。
 *
 * 组件内用 `themeMode` / `resolvedTheme`；切换用 `setThemeMode`。
 */
import { computed, ref } from 'vue'
import { isTauri } from '@tauri-apps/api/core'
import { emit, listen } from '@tauri-apps/api/event'
import { getCurrentWindow } from '@tauri-apps/api/window'

export const THEME_MODES = ['system', 'light', 'dark'] as const
export type ThemeMode = (typeof THEME_MODES)[number]
export type ResolvedTheme = 'light' | 'dark'

const STORAGE_KEY = 'pagescope.theme'
const THEME_EVENT = 'pagescope:theme'

const isThemeMode = (value: string | null | undefined): value is ThemeMode =>
  value === 'system' || value === 'light' || value === 'dark'

function readStoredMode(): ThemeMode {
  if (typeof window === 'undefined') return 'system'
  const stored = window.localStorage.getItem(STORAGE_KEY)
  return isThemeMode(stored) ? stored : 'system'
}

const systemPrefersDark =
  typeof window !== 'undefined' && typeof window.matchMedia === 'function'
    ? window.matchMedia('(prefers-color-scheme: dark)')
    : null

const mode = ref<ThemeMode>(readStoredMode())

/**
 * `matchMedia().matches` 只是个普通属性，不是响应式源。
 * 用 ref 镜像一份并在 change 时更新，`resolvedTheme` 才能真正跟着系统变。
 */
const systemDark = ref(systemPrefersDark?.matches ?? false)

/** 用户的选择（可能是 system）。 */
export const themeMode = computed(() => mode.value)

/** 实际生效的明暗值。 */
export const resolvedTheme = computed<ResolvedTheme>(() => {
  if (mode.value !== 'system') return mode.value
  return systemDark.value ? 'dark' : 'light'
})

/** 与 styles.css 里的 --app-bg 保持一致。 */
const WINDOW_BACKGROUND: Record<ResolvedTheme, string> = {
  light: '#ffffff',
  dark: '#14171c',
}

/**
 * 透明标题栏透出的是窗口背景色，跟随应用主题同步，
 * 避免手动切换明暗后标题栏和页面底色对不上。
 */
function syncWindowBackground(resolved: ResolvedTheme): void {
  if (!isTauri()) return

  getCurrentWindow()
    .setBackgroundColor(WINDOW_BACKGROUND[resolved])
    .catch(() => {
      // 权限缺失或平台不支持时忽略，页面本身不受影响
    })
}

function applyTheme(): void {
  if (typeof document === 'undefined') return

  const resolved = resolvedTheme.value
  document.documentElement.classList.toggle('dark', resolved === 'dark')
  document.documentElement.style.colorScheme = resolved
  syncWindowBackground(resolved)
}

export function setThemeMode(next: ThemeMode): void {
  mode.value = next
  if (typeof window !== 'undefined') {
    window.localStorage.setItem(STORAGE_KEY, next)
  }
  applyTheme()

  // 主窗口和设置窗口是两个独立 webview，靠事件让另一边立即跟随。
  if (isTauri()) void emit(THEME_EVENT, next)
}

if (isTauri()) {
  void listen<ThemeMode>(THEME_EVENT, (event) => {
    if (!isThemeMode(event.payload)) return
    mode.value = event.payload
    if (typeof window !== 'undefined') {
      window.localStorage.setItem(STORAGE_KEY, event.payload)
    }
    applyTheme()
  })
}

// system 模式下，系统切换深浅色时界面要跟着变。
// 无论当前是不是 system 都更新镜像值，切回 system 时才能拿到最新的系统偏好。
systemPrefersDark?.addEventListener('change', (event) => {
  systemDark.value = event.matches
  if (mode.value === 'system') applyTheme()
})

// 模块加载即应用一次，避免首屏先按浅色渲染再跳变。
applyTheme()
