/**
 * 桌面通道 —— 历史记录加载。
 *
 * 设置窗口和主窗口是两个独立 webview：设置窗口只负责把「要加载哪个任务」
 * 通过 Tauri 事件告诉主窗口，再由主窗口走 HTTP 业务通道取结果。
 *
 * 浏览器调试时没有 Tauri 事件，退回 localStorage + storage 事件，
 * 两个窗口同源即可通信。
 */
import { invoke, isTauri } from '@tauri-apps/api/core'
import { emit, listen } from '@tauri-apps/api/event'

const LOAD_HISTORY_EVENT = 'pagescope:load-history'
const LOAD_HISTORY_STORAGE_KEY = 'pagescope.load-history'

export interface LoadHistoryRequest {
  taskId: string
  oldPath: string
  newPath: string
}

/** 请求主窗口加载某条历史记录，并把主窗口带到前台。 */
export async function requestLoadHistory(
  request: LoadHistoryRequest,
): Promise<void> {
  if (isTauri()) {
    await emit(LOAD_HISTORY_EVENT, request)
    await invoke('focus_main_window')
    return
  }

  // 带上时间戳：连续加载同一条记录时，storage 的新值也必须变化。
  window.localStorage.setItem(
    LOAD_HISTORY_STORAGE_KEY,
    JSON.stringify({ ...request, at: Date.now() }),
  )
}

/** 主窗口监听加载请求，返回取消监听的函数。 */
export function onLoadHistory(
  handler: (request: LoadHistoryRequest) => void,
): () => void {
  if (isTauri()) {
    const pending = listen<LoadHistoryRequest>(LOAD_HISTORY_EVENT, (event) => {
      if (event.payload?.taskId) handler(event.payload)
    })
    return () => {
      void pending.then((unlisten) => unlisten())
    }
  }

  const onStorage = (event: StorageEvent) => {
    if (event.key !== LOAD_HISTORY_STORAGE_KEY || !event.newValue) return
    try {
      const payload = JSON.parse(event.newValue) as LoadHistoryRequest
      if (payload?.taskId) handler(payload)
    } catch {
      // 非法值忽略即可，不影响窗口其他逻辑
    }
  }
  window.addEventListener('storage', onStorage)
  return () => window.removeEventListener('storage', onStorage)
}
