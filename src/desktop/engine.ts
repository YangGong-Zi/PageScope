/**
 * 桌面通道 —— 引擎相关。
 *
 * 这里的每个函数都是一次 Rust invoke，或者监听 Rust 侧发出的引擎状态事件。
 * 业务请求不要写在这个目录。
 */
import { invoke, isTauri } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { i18n } from '@/i18n'

/** dev 下固定端口：Python 由 `pnpm py:dev` 跑在 8000，与 Rust 无关。 */
export const DEV_PORT = 8000

const ENGINE_READY_EVENT = 'engine-ready'
const ENGINE_FAILED_EVENT = 'engine-failed'
const ENGINE_EXITED_EVENT = 'engine-exited'

/** 轮询间隔 / 等待引擎就绪的上限。Rust 侧握手超时是 20s，这里留一点余量。 */
const PORT_POLL_INTERVAL_MS = 300
const PORT_WAIT_TIMEOUT_MS = 25_000

let cached: number | null = null
let pendingPort: Promise<number> | null = null
let engineFailure: string | null = null

/**
 * 拿到 Python 引擎监听的端口。
 *
 * ⚠️ 打包后 sidecar 是在 Rust 的 setup 线程里异步启动的，主窗口可能先加载完。
 *    所以不能「一次拿不到就抛错」，否则首次启动会卡在「引擎连接中」，
 *    用户必须 reload 页面才能恢复。这里轮询到就绪或超时为止。
 *    并发调用共享同一个 Promise，避免同时发一堆 invoke。
 */
export async function getApiPort(): Promise<number> {
  if (cached !== null) return cached

  if (import.meta.env.DEV) {
    cached = DEV_PORT
    return cached
  }

  if (!pendingPort) {
    pendingPort = waitForPort().finally(() => {
      pendingPort = null
    })
  }
  return pendingPort
}

async function waitForPort(): Promise<number> {
  const deadline = Date.now() + PORT_WAIT_TIMEOUT_MS

  for (;;) {
    if (engineFailure) throw new Error(engineFailure)

    const port = await invoke<number | null>('get_api_port')
    if (port != null) {
      cached = port
      engineFailure = null
      return port
    }

    if (Date.now() >= deadline) {
      throw new Error(i18n.global.t('error.engineNotReady'))
    }
    await new Promise((resolve) => setTimeout(resolve, PORT_POLL_INTERVAL_MS))
  }
}

export interface EngineInfo {
  port: number
  pid: number
}

export function engineInfo(): Promise<EngineInfo | null> {
  return invoke<EngineInfo | null>('engine_info')
}

export interface EngineEvents {
  ready?: (info: EngineInfo) => void
  failed?: (message: string) => void
  exited?: () => void
}

/**
 * 主窗口监听引擎生命周期事件。
 *
 * Rust 侧在 sidecar 握手成功后 emit `engine-ready`，启动失败 emit
 * `engine-failed`，运行中崩溃 emit `engine-exited`。返回取消监听的函数。
 */
export function watchEngine(events: EngineEvents): () => void {
  if (!isTauri()) return () => {}

  let disposed = false
  const unlisteners: Array<() => void> = []
  const track = (pending: Promise<() => void>) => {
    void pending.then((unlisten) => {
      if (disposed) unlisten()
      else unlisteners.push(unlisten)
    })
  }

  track(
    listen<EngineInfo>(ENGINE_READY_EVENT, (event) => {
      events.ready?.(event.payload)
    }),
  )
  track(
    listen<string>(ENGINE_FAILED_EVENT, (event) => {
      events.failed?.(event.payload)
    }),
  )
  track(
    listen(ENGINE_EXITED_EVENT, () => {
      events.exited?.()
    }),
  )

  return () => {
    disposed = true
    for (const unlisten of unlisteners) unlisten()
    unlisteners.length = 0
  }
}

// 模块级监听：让已经发起的 getApiPort 等待尽快结束，而不是空等到超时。
// 每个 webview 各注册一份，互不影响。
if (isTauri()) {
  void listen<EngineInfo>(ENGINE_READY_EVENT, () => {
    engineFailure = null
  })
  void listen<string>(ENGINE_FAILED_EVENT, (event) => {
    engineFailure = event.payload || i18n.global.t('error.engineNotReady')
  })
  void listen(ENGINE_EXITED_EVENT, () => {
    cached = null
    pendingPort = null
    engineFailure = i18n.global.t('app.engine.exited')
  })
}
