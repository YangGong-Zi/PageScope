/**
 * 桌面通道 —— 引擎相关。
 *
 * 这里的每个函数都是一次 Rust invoke。业务请求不要写在这个目录。
 */
import { invoke } from '@tauri-apps/api/core'
import { i18n } from '@/i18n'

/** dev 下固定端口：Python 由 `pnpm py:dev` 跑在 8000，与 Rust 无关。 */
export const DEV_PORT = 8000

let cached: number | null = null

/**
 * 拿到 Python 引擎监听的端口。
 *
 * dev 模式下 sidecar 不由 Rust 拉起（Python 是 `pnpm py:dev` 单独跑的），
 * 所以 invoke 会返回 null，这里退回固定端口。
 */
export async function getApiPort(): Promise<number> {
  if (cached !== null) return cached
  if (import.meta.env.DEV) {
    cached = DEV_PORT
    return cached
  }
  const port = await invoke<number | null>('get_api_port')
  if (port == null) {
    throw new Error(i18n.global.t('error.engineNotReady'))
  }
  cached = port
  return cached
}

export interface EngineInfo {
  port: number
  pid: number
}

export function engineInfo(): Promise<EngineInfo | null> {
  return invoke<EngineInfo | null>('engine_info')
}
