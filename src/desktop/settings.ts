/**
 * 桌面通道 —— 设置窗口。
 *
 * 窗口由 Rust 侧创建（label 固定为 settings），重复打开时聚焦已有窗口。
 * 浏览器调试时退化为 window.open，方便在没有 Tauri 的环境里看界面。
 */
import { invoke, isTauri } from '@tauri-apps/api/core'

export async function openSettingsWindow(title: string): Promise<void> {
  if (!isTauri()) {
    window.open(
      `${window.location.pathname}?view=settings`,
      'pagescope-settings',
      'width=560,height=420',
    )
    return
  }

  await invoke('open_settings_window', { title })
}
