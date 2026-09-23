/**
 * 业务通道 —— 前端到 Python 的唯一出口。
 *
 * ⚠️ 这里只放业务请求。桌面能力（文件对话框、窗口）走 src/desktop/。
 *    别在业务代码里直接 import invoke。
 */
import axios, { type AxiosInstance } from 'axios'
import { getApiPort } from '@/desktop/engine'

let instance: AxiosInstance | null = null

/**
 * baseURL 的两种形态：
 *
 *   dev  → '/api'，由 vite proxy 转发到 127.0.0.1:8000。
 *          浏览器和 tauri dev 都能用，且不涉及跨域。
 *   prod → 'http://127.0.0.1:<动态端口>'，端口由 Rust spawn 引擎后回传。
 *          这时前端 origin 是 tauri://localhost，属于跨域，
 *          需要 Python 侧的 CORS 放行（见 server/app/api.py）。
 */
export async function apiBaseURL(): Promise<string> {
  if (import.meta.env.DEV) return '/api'
  const port = await getApiPort()
  return `http://127.0.0.1:${port}`
}

export async function http(): Promise<AxiosInstance> {
  if (instance) return instance
  instance = axios.create({
    baseURL: await apiBaseURL(),
    timeout: 60_000,
  })
  return instance
}

/** 页面图片的完整 URL。图片展示不需要 CORS，<img> 直接引用即可。 */
export async function imageURL(path: string): Promise<string> {
  const base = await apiBaseURL()
  return `${base}${path}`
}
