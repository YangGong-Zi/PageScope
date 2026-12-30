/** 平台判断与快捷键文案。 */

const ua = typeof navigator === 'undefined' ? '' : navigator.userAgent

export const isMac = /Macintosh|Mac OS X/.test(ua)
export const isWindows = /Windows/.test(ua)

/** macOS 用 ⌘，其他平台用 Ctrl。 */
export const commandKeyLabel = isMac ? '⌘' : 'Ctrl'

/** 设置弹窗快捷键：macOS 为 ⌘,，其他平台为 Ctrl,。 */
export const settingsShortcutLabel = `${commandKeyLabel},`
