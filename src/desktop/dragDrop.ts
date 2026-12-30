/**
 * 桌面通道 —— 系统文件拖入。
 *
 * 为什么不用 el-input / HTML5 drop：
 * - 业务要的是磁盘绝对路径（交给 Python 引擎读文件），而 `File` 对象出于
 *   安全考虑不暴露路径，Tauri v2 也移除了 `File.path`。
 * - Tauri 默认 `dragDropEnabled: true`，系统文件拖入不会触发 HTML5 `drop`
 *   事件，只能靠 `onDragDropEvent` 拿到 paths 与坐标。
 * - 与点选文件（dialog plugin 的 `open()`）一致：两条路最终都只产出路径。
 *
 * 这里只把路径与坐标交出去，读文件仍是 Python 的事。
 */
import { isTauri } from '@tauri-apps/api/core'
import { getCurrentWebview } from '@tauri-apps/api/webview'
import { isWindows } from '@/utils/platform'

export interface DropPoint {
  x: number
  y: number
}

export interface FileDropHandlers {
  /** 文件刚被拖入 webview，坐标是相对 webview 左上角的 CSS 像素 */
  enter?(paths: string[], position: DropPoint): void
  /** 文件在 webview 内移动 */
  over?(position: DropPoint): void
  /** 文件在 webview 内松手 */
  drop?(paths: string[], position: DropPoint): void
  /** 文件被拖出 webview 或拖拽取消 */
  leave?(): void
}

/**
 * 把事件上报的坐标统一成 CSS 像素，可直接和 getBoundingClientRect 比较。
 *
 * ⚠️ Tauri 类型上标的是 PhysicalPosition，但只有 Windows 的 WebView2 给的是
 *    物理像素；macOS（WKWebView）和 Linux（GTK）给的已经是逻辑坐标（point）。
 *    在 Retina 屏上如果一律除以 devicePixelRatio，坐标会偏左，右半边永远
 *    命不中右侧槽位。
 */
function toCssPoint(position: DropPoint): DropPoint {
  if (!isWindows) return position
  const scale = window.devicePixelRatio || 1
  return { x: position.x / scale, y: position.y / scale }
}

/**
 * 监听文件拖入当前 webview，返回取消监听的函数；浏览器调试环境下为空操作。
 *
 * 走 Tauri 事件而非 DOM drop / el-input：只有它能拿到绝对路径，且不会和
 * Tauri 默认开启的 dragDropEnabled 冲突（见文件头说明）。
 */
export function watchFileDrop(handlers: FileDropHandlers): () => void {
  if (!isTauri()) return () => {}

  let disposed = false
  let unlisten: (() => void) | null = null

  void getCurrentWebview()
    .onDragDropEvent((event) => {
      const payload = event.payload
      switch (payload.type) {
        case 'enter':
          handlers.enter?.(payload.paths, toCssPoint(payload.position))
          break
        case 'over':
          handlers.over?.(toCssPoint(payload.position))
          break
        case 'drop':
          handlers.drop?.(payload.paths, toCssPoint(payload.position))
          break
        case 'leave':
          handlers.leave?.()
          break
      }
    })
    .then((fn) => {
      if (disposed) fn()
      else unlisten = fn
    })

  return () => {
    disposed = true
    unlisten?.()
    unlisten = null
  }
}
